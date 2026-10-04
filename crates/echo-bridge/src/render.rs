//! Bounded, Qt-independent file rendering through the existing native exporter.
//! The caller owns graph admission and publication; this module only writes a
//! fresh candidate, and removes its own incomplete file on failure.
use crate::{BridgeError, BridgeErrorKind, ffi, native_path};
use std::{
    fs::{self, File, OpenOptions},
    io::{Seek, SeekFrom, Write},
    path::Path,
    time::{Duration, Instant},
};

/// Initial headless projection: identity processing plus source trim/gain/fades.
#[derive(Debug, Clone, Copy)]
pub struct RenderControls {
    pub trim_start_millis: u64,
    pub trim_end_millis: u64,
    pub fade_in_millis: u64,
    pub fade_out_millis: u64,
    pub gain_centibels: i16,
}

/// Measurements of the encoded candidate, not a publication receipt.
#[derive(Debug)]
pub struct RenderEvidence {
    pub frame_count: u64,
    pub size_bytes: u64,
    pub sample_rate: u32,
    pub channel_count: u32,
    pub bit_depth: u16,
    pub integrated_lufs: f32,
    pub true_peak_dbtp: f32,
}

pub(crate) struct RenderSink {
    file: File,
    deadline: Instant,
}
impl RenderSink {
    pub(crate) fn write(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.file.write_all(bytes)
    }
    pub(crate) fn seek(&mut self, offset: u64) -> std::io::Result<()> {
        self.file.seek(SeekFrom::Start(offset)).map(|_| ())
    }
    pub(crate) fn expired(&self) -> bool {
        Instant::now() >= self.deadline
    }
}
fn failure(error: impl std::fmt::Display) -> BridgeError {
    BridgeError::new(BridgeErrorKind::EngineRejected, error.to_string())
}

/// Renders a canonical 48 kHz stereo PCM24 WAV into a new absolute candidate.
/// No existing file is truncated, and no Catalog or original is modified.
/// The cooperative deadline covers rendering, not arbitrary blocking input I/O.
///
/// # Errors
/// Rejects invalid controls, existing candidates, native failures or deadlines.
pub fn candidate(
    source: &Path,
    output: &Path,
    controls: RenderControls,
    comment: &str,
    timeout_ms: u32,
) -> Result<RenderEvidence, BridgeError> {
    let duration = controls
        .trim_end_millis
        .checked_sub(controls.trim_start_millis)
        .filter(|duration| *duration > 0)
        .ok_or_else(|| failure("invalid source trim"))?;
    if !output.is_absolute()
        || !(1..=30_000).contains(&timeout_ms)
        || !(-2400..=1200).contains(&controls.gain_centibels)
        || controls.fade_in_millis > duration
        || controls.fade_out_millis > duration - controls.fade_in_millis
    {
        return Err(failure(
            "invalid render controls, candidate path or deadline",
        ));
    }
    let source = native_path(source)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(output)
        .map_err(failure)?;
    // From here on this operation, and only this operation, owns the candidate.
    let mut sink = RenderSink {
        file,
        deadline: Instant::now() + Duration::from_millis(u64::from(timeout_ms)),
    };
    let result = (|| {
        let wire = ffi::render_audio_bridge(
            &source,
            &ffi::FfiRenderControls {
                trim_start_millis: controls.trim_start_millis,
                trim_end_millis: controls.trim_end_millis,
                fade_in_millis: controls.fade_in_millis,
                fade_out_millis: controls.fade_out_millis,
                gain_centibels: controls.gain_centibels,
            },
            &mut sink,
            comment,
        )?;
        if sink.expired() {
            return Err(failure("[render_cancelled] render deadline elapsed"));
        }
        sink.file.sync_all().map_err(failure)?;
        Ok(RenderEvidence {
            frame_count: wire.frame_count,
            size_bytes: wire.size_bytes,
            sample_rate: wire.sample_rate,
            channel_count: wire.channel_count,
            bit_depth: wire.bit_depth,
            integrated_lufs: wire.integrated_lufs,
            true_peak_dbtp: wire.true_peak_dbtp,
        })
    })();
    drop(sink);
    if result.is_err() {
        let _ = fs::remove_file(output);
    }
    result
}

#[cfg(test)]
mod tests;
