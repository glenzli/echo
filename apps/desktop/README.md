# Echo desktop

## Wave library boundary

`LibraryImport.qml` classifies files from a single picker. Ordinary audio uses
stream inspection and owned-media intake. Saved Wave projects use the Wave renderer
and appear in the same Library or Materials collection when their audio is ready.
A Wave project whose first render failed is available from the import status action.

The main library shell opens Wave for selected recordings, a set of sources or a
saved assembly revision through `WaveLibraryController`. The Rust private editor
owner copies the exact selected source bytes, saved processing and disclosure into
a new `.wave` project. Wave can also open older `.echo` archives. Collecting a
finished export queues the established
owned-media intake with an explicit memory/material destination. It retains the
source identity of available byte-identical recordings and imports the embedded
source disclosure from exported media. Echo can associate the result with the saved
versions selected in the library when the user confirms the link. Linked intake
checks the selected output's byte identity again when staging it. The library
records both sides of the link with the collection update and analysis intent.
The Related sounds view resolves either side and can unlink the pair. Wave never
opens the Echo Library database.

`wave_editing_copies` records each verified private copy beside the library's
relationship ledger. The return workflow resolves the chosen copy's immutable
source selection at admission. The relative path under `wave-handoffs` lets Echo
identify projects it prepared. Capability discovery and project preparation run
off the GUI thread.

`WaveListeningController` captures a saved project and requests Wave's
`--editor-stdio --render-listening` capability off the GUI thread. Wave uses its
normal mixdown renderer inside a disposable private project. Echo owns pending
attempts, content-addressed audio intake and default edition selection in
`wave_listening`. Publication verifies the requested attempt and audio identity
in the same transaction as media admission. Existing auditions keep their
captured media when the default edition changes. A failed or interrupted render
can be retried from the sound's **Listening versions**. That dialog also selects
the default edition and can finish a project-backed sound as audio.

`WaveApplication` owns the executable preference and capability probe. Editing,
background rendering, and Settings use the same discovery order. Wave defaults
to local discovery. A manually selected app or executable is persisted after
successful validation. `ECHO_WAVE_BINARY` remains an explicit launch override.

`EchoDialog` and `EchoDialogFooter` provide tokenized headers, overlays, and
content-sized actions for Library dialogs. `EchoSettingsDialog` uses those controls
and exposes appearance, listening defaults, launch scanning, Wave and Infer Runtime.

The isolated Qt integration check exercised the normal selected-recording route and
native `WaveLibraryController` against a test Library and an actual Wave mixdown
containing accepted Vox speech. The launched Wave opened the private `.echo`
project with a distinct asset identity and byte-identical Original. Echo's
background intake completed, kept the original path and bytes, retained the mix
as a second memory and read its `ai_generated` disclosure. Regression tests
also cover transferring a pinned adjustment and assembly revision and retaining
existing membership and paths on byte-identical return. Set
`ECHO_DEBUG_WAVE_COLLECTION` to the exported audio and
`ECHO_DEBUG_WAVE_COLLECTION_REPORT` to a new report path when launching the Debug
app with an explicit isolated catalog and cache for this check. The test uses
Wave's independent editing root and a test-only Runtime endpoint.

## Memory startup

The Revisit home resolves its bounded catalog sections, visible album covers and
initial inspector selection through the same scoped summaries used for Wave
audition. Navigation totals are available before the full browse projection.
Unfiltered memory search can show local index hits while a background reader
prepares the compact browse metadata. Queries inside a collection or with
active filters wait for that exact scope. Final ranking uses the same calibrated
browse metadata as the full library, and a selection made from the initial
results follows the recording identity. The worker sends one encoded projection to
the search view. Available facet options are calculated when the advanced filter
popup opens. The inspector reads the full summary of
the selected match. Ordinary browsing loads the complete collection on first
use. The library manager uses a separate path-only projection with the same
selected Wave edition rule.

## Listening mode

`ListeningMode.qml` presents the selected library results, order, interval and
keyboard transport. `ListeningSession.qml` freezes a pass and owns pause, manual
navigation and automatic advancement. `PlaybackController` reports the identity
of a stream when its decoded frames have drained and distinguishes source errors
from audio output interruptions. Listening skips failed sources and parks when
the shared transport is stopped, replaced or loses its output. Tape uses the same
completion contract. The driver is reused for the same output device.
The existing `ListeningProgressTracker` writes per-sound continuity.

## Compatibility engine

The remaining editor documentation describes the retained historical engine and
its compatibility/recovery surfaces.

The first macOS shell is a native Qt Quick application backed by the Rust memory
engine and the C++ audio engine:

```text
startup Memory Library / catalog session
  → DesktopBackend (Qt facade over the CXX ABI)
  → echo-desktop-bridge (long-lived LibrarySession)
  → echo-catalog single writer
  → recordings and accepted mix editions projected as bounded summaries
```

`AudioExportSettings.qml` owns the shared format/rate/channel/bitrate presentation for
single-source, assembly and batch delivery. `AssemblyExportDialog.qml` adds destination
selection; native controllers snapshot options before background work and preserve atomic
publication and source disclosure. `echo::audio::AudioExporter` owns streaming conversion
and WAV/FLAC/MP3/AAC encoding; the existing processing graph remains at 48 kHz stereo.
WAV delivery includes PCM16/24 and float32, with FFmpeg's automatic RF64 large-file mode.
Lossy export measurements describe the PCM before compression.

`AudioStreamImportController` owns asynchronous manual intake inspection and explicit
multi-audio-track selection, presented by `AudioStreamImportDialog.qml`. It preserves the
complete container under content-addressed `media/container-audio`, then copies selected
codec packets into MKA with original SHA-256, filename and stream-index metadata. Portable
projects retain both files. Single-track intake keeps its original path. File dialogs, drop
and independent command-line intake share this route; automatic directory discovery still
uses the first audio stream. The shared extension registry in `echo-core::audio_formats`
is a probe candidate list, not a guarantee that arbitrary files with those suffixes decode.
`ffmpeg_input` shares safe stream/tag/container duration fallback with probing and playback.
`ffmpeg_timing` resolves ADTS/ASF/Opus decoder timing with a bounded-memory first inspection;
a 32-entry scalar cache keyed by local file identity avoids repeating that scan during editing.
Initial decoding preserves codec priming, and compressed seeks decode preceding packets before
publishing the requested range. No timing inspection produces or retains additional audio.
`scripts/prepare_audio_format_fixtures.py` creates deterministic local format/selection/error
fixtures for the native contract tests without downloading media.
`infer_runtime::speech_input` adapts additional speech-model containers through bounded,
short-lived analysis WAV proxies, verifies original identity and removes proxies on success
or failure. Transcription/alignment evidence retains original source time; no new asset is admitted.

Selecting a recording plays it through `PlaybackController` (Qt 6.11 callback
API over the C++ engine's SPSC ring) and renders its cached waveform pyramid
(`WaveformView`). One `QAudioSink` is reused for the controller lifetime —
disposing CoreAudio units on replay crashes Qt 6.11.1 — so the engine always
drives a stereo 48 kHz float device format.

Sound editing is a peer workspace rather than a mode hidden inside the library.
Audio Space owns browsing, listening, and evidence inspection; Sound
Adjustments inherits the current selection and owns the first non-destructive
editing surface. Trim range, fades, and output gain remain a draft until
explicitly saved as an append-only catalog revision. Preview compiles those
authored units into the C++ producer path; the Qt audio callback still only
copies prepared frames. Audio Space playback consumes the saved revision and
never mutates adjustment parameters.

`SoundEditorTimeline.qml` owns the editor's high-frequency interaction state:
time projection, logarithmic zoom, horizontal navigation, direct trim and fade
handles, time selection, the clip-gain dB line, playhead, and transient gesture
readouts. `TimeRangeDialog.qml` owns exact-time entry and validation for source
selection and arrangement navigation; `Timecode.js` parses and formats milliseconds.
These commands change view state without creating an audio revision.
Its `SourceEditTimeline.qml` overlay owns source-anchored segment
discovery and the contextual split, hide, mute, restore, gap, and mask actions;
`EffectMaskEditor.qml` keeps multi-effect selection and soft mask edges with the
authored serial chain rather than presenting a branch graph.
`SoundAdjustmentDraft.qml` owns validation, gesture-coalesced
undo/redo history, saved-state comparison, and explicit publication.
`SoundAdjustmentEditor.qml` composes the bottom precision console. Its
`SoundSignalChain.qml` keeps clip/preamp and master output pinned around an
independently scrolling insert list, while `AdvancedEffectsRack.qml` owns the
resizable horizontal split between that navigation and the selected node's
parameter surface. The workspace owns the outer vertical split with the
timeline, so both ratios can be resized without changing draft semantics.
Meanwhile,
`SoundEditingWorkspace.qml` owns source, transport, selection looping,
adjusted/original audition, backend lifecycle, and the small command projection
consumed by the window chrome. It retains the current immutable source waveform
across metadata and transcript refreshes, invalidating it when source identity,
availability, duration, or preserved assembly revision changes.
`EchoWindowChrome.qml` shares the 44 px titlebar,
native safe areas, surface and drag gesture between both application shells.
`EchoWorkspaceTab.qml` shares icon navigation and the selection marker between both shells.
`IndependentTitleBar.qml` owns the project identity, active-editor history and icon document actions; native
window titles remain available to macOS menus without a second painted titlebar.
`MainTitleBar.qml` presents editor-wide draft
state and undo/redo beside the workspace navigation; the inspector does not
duplicate global history commands. Pointer movement never
persists or recompiles playback; the prepared graph is rebuilt only when the
user explicitly auditions the changed draft.

`PlaybackSessionHandoff` owns the control-thread publication and reclamation of
sessions borrowed by the audio callback. Replaced sessions survive in-flight reads,
then retire on the control thread; a temporary cleanup timer also runs after stop
or pause. Replaying does not accumulate decoder buffers until the window closes,
and the callback never allocates, releases shared ownership, or destroys a session.

Sound Assembly is a third peer workspace. `SoundAssemblyWorkspace.qml` owns
the versioned document, bounded undo/redo history, timeline commands, preview,
and mixdown presentation. `AssemblyHistoryDialog.qml` owns paginated revision selection
and isolated A/B audition; `AssemblyVersionComparison.js` compares authored changes.
Comparing does not save or publish. Restoring routes through workspace undo/redo,
and saving the restored draft appends a revision without replacing a retained listening version.
`SoundAssemblyInspector.qml` owns compact clip/master parameter presentation,
reusing track colors and typography; it dispatches edits to the workspace
without owning another undo stack. `EchoValueSpinBox.qml` owns themed numeric
input, and `EchoTimeSpinBox.qml` adds the seconds-to-milliseconds projection.
`SoundAssemblyTrack.qml` owns a lane and its fixed mix controls.
`SoundAssemblyMarkers.qml` owns named-point/range navigation and precision fields;
`SoundAssemblyMarkerLane.qml` displays their composition-time positions. `M` adds a
point, `Shift+M` names the selected span, and `Alt+Left/Right` navigates points.
Annotations persist in assembly revisions and portable projects, use their own
UUIDs, and remain fixed when clips move or ripple-delete. Out-of-audio entries
remain editable but cannot start invalid playback. Named-range boundaries bind
the preview window; editing those boundaries invalidates it. Domain validation
lives in `assembly/marker.rs`; omitted/empty annotations preserve legacy JSON.
Track gain, pan, mute, solo and master gain can change during audition, including
undo/redo and paused playback. Drag samples remain temporary; release records
one history step. `SoundAssemblyController` admits only controls over the same
pinned source/topology snapshot. The producer coalesces bounded control updates
and ramps for 10 ms; buffered audio remains intact (up to 16,384 frames ahead).
`EchoStereoMeter.qml` displays stereo peaks after each track fader and before
master processing. These are producer-side readings, ahead of audible output by
the current preview buffer. Clip/source/limiter changes still invalidate preview.
`SoundAssemblyClip.qml` owns the complete
move, trim and fade gesture lifecycle; `SoundAssemblyEditing.js` owns bounded
geometry, magnetic snapping, split/crossfade transforms and source-time mapping.
`SoundAssemblySelection.js` owns atomic batch transforms for transient clip
selections, including shared movement limits and source-preserving ripple cuts.
Command/Control- or Shift-click toggles selection; dragging a selected clip moves
the selection, while Alt-drag slips only the active source inside fixed boundaries.
`AssemblyWaveformController` serializes asynchronous source waveform reads and
retains a bounded min/max pyramid for the active project's sources (at most 8192
buckets in the finest presentation level). Mix-only edits reuse that projection
without republishing it; the view chooses its level to match the visible width. The overview
follows pinned source segments and gaps; it does not claim to show rendered DSP.
Library selection creates a sequence or layered document. Every clip pins an
exact asset adjustment revision. `SoundAssemblyController` first renders each
unique pinned revision through the existing single-sound offline renderer.
`PreparedAssemblySourceCache` reuses canonical sources by source bytes, pinned
adjustment identity, impulse-response bytes and renderer version. Writes are atomic,
cancellation never admits partial outputs, and completed jobs evict unused sources
toward a 4 GiB cache budget. Sources pinned by the active preview remain available
even when they exceed that budget. The cache is private to the editing process and
removed on exit. The controller
then feeds the resulting canonical 48 kHz stereo sources to `AssemblyMixer`,
which executes fixed 4096-frame blocks for both preview and PCM24 WAV mixdown.
`PreparedPcmReader` reads Echo's canonical PCM16/PCM24 WAV blocks directly on that
producer, with no per-clip DSP pipeline or decoder thread. Other source layouts
retain the general decoder path. Reads validate the header and physical data size.
`AssemblyPlaybackSession` mixes on a producer thread into a 16384-frame ring,
and `PlaybackStream` is the device-facing transport for either a source DSP
session or an assembly. The cache pins every source referenced by the prepared
preview, including future clips, while exports may trim other cached sources.
Preview readiness no longer represents a completed mixed WAV. Catalog publication happens
only after an atomic output commit and records the assembly revision, Original
hashes, pinned adjustment revisions, and output hash.

Sources and the inspector can be collapsed independently. The ruler, grid and
playhead share the scrolling timeline's coordinates. Preview reuse is bound to
the authored document and preview range, including exact source versions; saving after an edit
cannot reuse an older preview. Space toggles playback, S splits at the playhead,
Cmd/Ctrl+D duplicates after the clip, arrows nudge 10 ms (Shift: 100 ms), F fits
the project, and +/- zoom. Shift bypasses magnetic snapping while dragging.
Right-click a clip for crossfade and same-track gap-closing deletion. Selected-clip
range preview mixes all tracks over that interval; repeat playback reuses this render.
This is bounded offline preview, not live mixer automation.

`SoundGainEnvelope.qml` owns viewport-sized point gestures; `SoundAutomation.js`
owns source-time dB interpolation and deterministic ducking geometry.
`SoundDuckingPanel.qml` detects original-waveform peak activity in bounded per-clip
steps, maps it through source cuts/gaps, and generates replacement envelopes for
one target track. It reports source activity, not speech detection or post-effect
loudness. Applying a candidate is one undo step. Gain envelopes remain editable,
bypassable, persistent, and stable under move, split and trim; the native mixer uses
the same source-time dB interpolation for preview and export. `echo-domain`'s
`assembly/envelope/remap.rs` re-anchors curves on surviving original audio when
a precision edit changes source topology; restored audio starts at unity gain.
A remapping that exceeds the keyframe limit rejects the revision transaction.

Interaction references: [Audition clip editing](https://helpx.adobe.com/ca/audition/using/arranging-editing-multitrack-clips.html),
[Audacity tracks and clips](https://manual.audacityteam.org/man/audacity_tracks_and_clips.html),
and [Ardour fades](https://manual.ardour.org/editing-and-arranging/create-region-fades-and-crossfades/).

Focused checks: `node --test apps/desktop/tests/assembly_editing_contract.mjs`
and `python3 scripts/test_assembly_ui.py` (Qt Quick Test mouse gestures). For a
native fixture workflow, prepare an external directory with
`scripts/prepare_multitrack_demo.py <directory> --operator-credential <protected-local-operator-file>`.
The tool downloads two hash-pinned CC0 sounds and requests a new descriptive
synthetic voice through Infer Runtime, without changing Echo's consumer grants.
It keeps audio, license/source attribution, request and job evidence outside Git.
On Python installations without configured CA certificates, set `SSL_CERT_FILE`
to the host's trusted CA bundle; do not disable certificate verification.
Import `Rain in the gutter.mp3` into an isolated catalog with `echo-cli import`,
then launch Echo against that catalog with `ECHO_DEBUG_MULTITRACK_ROOT=<directory>`
and `ECHO_DEBUG_MULTITRACK_REPORT=<absolute-report.json>`. The opt-in workflow
checks three source waveforms, crossfade, undo, ripple deletion, preview identity,
seek and mix provenance, and captures the actual native pages.

Set `ECHO_DEBUG_COMPLEX=1` on that workflow to additionally exercise eight
tracks and 32 overlapping clips, exact save/reopen, render cancellation and
retry, UI heartbeat timing, and all 32 source references in the accepted mix.

`SpectrogramPalette` owns both the displayed spectral colors and their energy
legend. Quiet bins are dark blue; increasing intensity passes through teal to
warm highlights. The palette has monotonically increasing measured luminance,
including in grayscale. Spectral selection uses a light edge with a dark rim
and a translucent fill so underlying energy remains visible. `Theme.qml` owns
waveform/background contrast independently in light and dark appearances.
Arrangement clips keep their track hue while adjusting waveform brightness for
each appearance. Fade curves show only authored fade regions, with a narrow
surface-colored rim to separate them from peaks. Native pixel checks cover all
eight track colors in both appearances, including Retina capture scale.

`SemanticSearchController` runs one inference request at a time and keeps only
the latest pending query. Clear, source endpoint changes and obsolete results
cannot restart discarded requests or publish stale hits. Its asynchronous
contract uses a controllable slow/failing boundary; live AI checks remain a
separate validation of Runtime authorization, actual model output and retrieval.

Native `echo-audio-workflow-contract-test` composes noise-profile learning,
spectral attenuation, segments, fades, gain, dynamics, effects and multitrack
mixing, then compares preview PCM against exported PCM24. Audio input owners
share `cpp/echo-audio/src/ffmpeg_input.*`: recognized RIFF/RF64/RIFX WAVE headers
select the WAV demuxer before FFmpeg probing, avoiding periodic PCM being
misidentified as transport streams. Only native DSP code is optimized in Debug;
debug symbols and normal floating-point semantics remain enabled.

`SoundSourceBrowser.qml` owns the editor's project, memory and material bins and
is reused for the global material page. `desktop_sound_library.cpp` exposes
collection membership, queued durable imports and memory destinations.
Editing names use `SoundSemantics.sourceTitle`: explicit user captions, embedded
source titles or filenames remain stable when AI analysis arrives. Model event
labels in the source browser are marked as AI suggestions.
`SoundPlaybackSource.qml` maps saved processing into either the main transport
or the independent material audition transport. `MemorySourceReferences.qml`
shows the exact source snapshot of an accepted listening edition.

“Keep in memories” renders to `media/memories` beside the catalog, commits and
hashes the output, then pins that export as the memory's listening edition.
Saving a project alone leaves the accepted edition unchanged. Imported materials
live in `media/materials`; neither directory is a rebuildable cache. Global
collection removal preserves project references and bytes.

Opening a clip in the existing precision editor carries its exact source
revision and project context. Saving writes an isolated adjustment revision and
an updated project revision together. It leaves the recording's current saved
adjustment unchanged. Returning to the project preserves the selected clip and
playhead. The post-render spectral working-copy route stays in the standalone
sound editor until it has an independent project-scoped lifecycle.

QML never opens SQLite, calls FFmpeg, or interprets cache paths. Theme tokens
live in [`qml/Theme.qml`](qml/Theme.qml); components follow the series naming
convention (`EchoButton`, ...) shared with Shadow.

Sound collections remain split by authority. `SoundAlbumState.qml` owns the live
projection and mutation lifecycle for durable user collections and rebuildable
suggestions; `AudioLibrarySidebar.qml` owns creation, rename, delete, and
suggestion-confirmation presentation; `SoundSelectionToolbar.qml` owns the
selected sound's membership popup. `AudioSpaceWorkspace.qml` only composes
those owners into filtering and selection.

## Independent editing

`Echo --edit [audio files…]` and `Echo --project /path/project.wave` delegate to
the local Wave app. The historical `IndependentEditor.qml` is exercised by the
isolated fixture mode with `ECHO_DEBUG_INDEPENDENT_ROOT` and
`ECHO_DEBUG_INDEPENDENT_REPORT`. It operates on a private catalog and supports the
saved-state tool handoff regression checks.

`independent_editor_controller.*` owns process entry, a locked recovery directory,
async source admission and portable file operations. The shared `DesktopBackend`
and editing/rendering components attach only to that directory's project store.
`editor_session.rs` owns explicit source intake and the no-background-analysis
policy. `editor_project.rs` streams project-owned sources and processing files in
bounded chunks into a versioned SQLite `.echo` file; it validates resource paths,
lengths and hashes when reopening, and atomically replaces successful saves.
Private source/cache paths are relative to the editor process working directory;
opening a moved project requires no global asset registration or original path.

Source copies and append-only adjustment/assembly revisions remain separate from
original input files. The private working store also supports recovery after an
unclean exit; available sessions appear on the editor's empty page. A normal close
asks about unsaved project changes. Wave owns project recovery and durable project
saves in the product workflow.

## Build and run

```sh
cmake --preset desktop-dev
cmake --build --preset desktop-dev
../.echo-local-build/desktop-dev/apps/desktop/Echo.app/Contents/MacOS/Echo ./catalogs/demo.sqlite ./cache
```

The CMake graph requires Python 3 and builds `echo-desktop-bridge` with Cargo into its own target
directory. [`cmake/build_rust_bridge.py`](cmake/build_rust_bridge.py) binds Cargo's
reported static library to its build-script output, then syncs those CXX headers into a stable include root
([`cmake/sync_cxxbridge_headers.cmake`](cmake/sync_cxxbridge_headers.cmake)).
Headless smoke: `ECHO_DEBUG_SCREENSHOT=/tmp/echo.png ../.echo-local-build/desktop-dev/apps/desktop/Echo.app/Contents/MacOS/Echo <catalog> <cache>`

Set `ECHO_DEBUG_OPEN_EDITOR=1` with `ECHO_DEBUG_SCREENSHOT` to capture the
selected sound in the adjustment workspace after the catalog has loaded.
Set `ECHO_DEBUG_OPEN_ASSEMBLY=1` to capture the assembly workspace, or
`ECHO_DEBUG_CREATE_ASSEMBLY=1` to create a single-clip sequence from the
initially selected Library sound before capture.
Add `ECHO_DEBUG_ASSEMBLY_EXPORT=/path/mix.wav` to exercise exact-revision
preparation, assembly mixdown, atomic publication, and Catalog provenance in
one isolated smoke run.
Set `ECHO_DEBUG_REPLAY_EDITOR=1` to start, stop, and restart that adjusted
sound before capture; the transport timestamp proves the replacement session
is consumed by the packaged audio sink.
captures the first window and exits; add `ECHO_DEBUG_AUTOPLAY=/path/file` to
start playback first.

`EchoComboBox.qml` shares themed selectors across source browsing and project inspection; `Main.qml` supplies the matching palette to inherited Qt controls.

`MemoryWorkflowSmoke.qml` is an opt-in packaged integration contract. With an isolated
catalog containing a recording, set `ECHO_DEBUG_MEMORY_MATERIAL=file:///absolute/material.wav`
and `ECHO_DEBUG_MEMORY_REPORT=/absolute/report.json`. It exercises project material intake,
isolated clip precision editing, accepted mix publication, waveform access, draft retention
and project reopening, then exits with a JSON report and numbered window captures. It invokes
the same workspace handlers as the UI; pointer gestures and native file dialogs remain manual QA.

`SpectrogramView.qml` owns precise source-frequency selection, per-region repair
inspection, harmonic expansion and diagnostic audition. `SpectralRepairSurface.qml`
owns marquee/move/edge-resize gestures and `SpectralEditing.js` owns their bounded
source-time/Hz geometry. `SpectrogramPreviewController` serializes cancellable,
latest-wins native viewport analysis; `spectrogram_detail` performs channel-preserving
STFT analysis into uniform time buckets, with logarithmic/linear frequency projection,
2048/8192-frame resolution and display-floor control. This is source evidence, not a
rendered preview. The cached whole-file overview remains available to other consumers.

Spectral repair settings are explicitly passed to editor, library and source-browser
playback, whole-preview loudness analysis and single-file export. The catalog's library
projection restores the complete saved graph, including bypassed repair regions.
Source-band listening creates temporary diagnostic filters; it never writes an adjustment.
Spectral edits invalidate old audition identity. Source-preserving
attenuation remains distinct from future context healing and
note-level pitch correction. Interaction references: [Audacity spectral selection](https://manual.audacityteam.org/man/spectral_selection_toolbar.html)
and [Audition spectral ranges](https://helpx.adobe.com/ie/audition/desktop/editing-audio-files/selecting-audio.html).

`SpectralWorkflowSmoke.qml` exercises actual packaged playback, undo, save/readback,
reopening, source-band audition, loudness analysis and WAV export. Set
`ECHO_DEBUG_SPECTRAL_ROOT` to a fixture prepared by `scripts/prepare_spectral_demo.py`
and `ECHO_DEBUG_SPECTRAL_REPORT` to a JSON output path. The fixture has an isolated
catalog/cache, an analytically known two-tone source and an optional synthetic narration
with explicitly injected interference. `scripts/verify_spectral_demo.py` checks source
hashes, exported frequency attenuation, untouched audio outside the repair and catalog
integrity. Real mouse gestures and numerical controls are covered separately by
`tests/qml/tst_SpectralRepair.qml`.

`NoiseReductionPanel.qml` owns explicit noise capture, enable/bypass and parameter
controls within the spectral inspector. `NoiseProfileController` owns the cancellable,
bounded Original-only analysis job; `NoiseProfileProjection` and `NoiseProfileEditing.js`
preserve its complete versioned evidence across native playback and draft history.
`profiled_noise_reduction` learns a canonical power spectrum and computes shared stereo
gains in the existing spectral stream. `NoiseProfileSettings` stores the 1025 quantized
bins, source interval and processing parameters; absent profiles leave legacy JSON intact.
The temporary residue monitor never enters the saved graph or export path.
Streaming and in-place spectral processing share the same padded overlap kernel;
short sources, seek boundaries and first/last samples retain their source positions
without dividing edited Hann edges by near-zero weights.

`scripts/prepare_noise_profile_demo.py` prepares analytical noise/tone fixtures and a
noisy copy of a supplied synthetic narration. Set `ECHO_DEBUG_NOISE_ROOT` and
`ECHO_DEBUG_NOISE_REPORT` to run `NoiseWorkflowSmoke.qml` in the packaged app. It checks
stale learning results, capture without applying, native audition, saved readback,
loudness/export parity and diagnostic isolation. `scripts/verify_noise_profile_demo.py`
measures the actual WAV outputs against immutable source hashes and the clean narration.
The interaction follows the explicit sample/preview/residue workflow documented by
[Audacity](https://manual.audacityteam.org/man/noise_reduction.html) and
[Audition](https://helpx.adobe.com/audition/desktop/effects-reference/noise-reduction-restoration-effects.html).


## Explicit editor AI

`SelectionTranscriptionController` owns one background original-range request.
`SoundTranscriptPanel.qml` owns literal phrase search, checked sentences/aligned
units and review of speech-gap candidates. `EchoCheckBox.qml` keeps compact checked
selection and keyboard focus consistent with the editor's surface colors. Original audition includes 250 ms of
context for gaps; that context is excluded from edits. `SoundTranscriptEditing.js`
maps phrase hits to complete timed units and derives bounded gaps from speech
coverage, retaining edge padding and excluding uncertain zero-duration boundaries.
Gaps may contain ambience and require explicit acceptance; they are not silence detection.
Changing search, evidence, granularity, parameters or draft identity clears checks.
`SourceEditRanges.js` owns atomic source-range transforms used by
`SoundAdjustmentDraft.editSourceRanges`: merge overlaps, preserve existing
gain/fades/gaps, reject empty output or more than 128 segments, then publish once
to undo history. Keep selected hides the complement without restoring prior edits.
The core
`editor_transcription` owner creates a bounded proxy (up to five minutes), verifies
source content before and after inference, and retains the accepted Runtime model
and Job identity. Optional forced alignment supplies finer units only when its
text and timing match the transcript; otherwise sentence segments remain available. `SelectionTranscript` records never complete whole-source ASR
or enqueue library analysis. Independent projects retain this evidence in their
private portable catalog. Superseded source, draft or selection keys cannot accept
late results. The current synchronous ASR SDK exposes the Job ID only on completion:
Discard result prevents acceptance but does not promise to stop Runtime computation.

The editor source browser adds asynchronous semantic candidates after literal
matches, using a separate search presentation controller. Collection, project and
category filters remain authoritative. Similarity is labeled as a candidate, and
an unavailable Runtime leaves literal results usable. This reuses existing text and
CLAP indexes; it does not extend CLAP coverage to unindexed long recordings.

### Short click review

`ClickAnalysisController` serializes cancellable, latest-request Original scans (at most
five minutes) using `echo::audio::ClickCandidateAnalyzer`. Fixed blocks and the existing
DeClick processor's short history produce at most 256 displayed findings; candidate
counting excludes decode context. Detection is deterministic and may include percussion.
`SoundClickRepairPanel.qml` owns review, selection and contextual source/adjusted audition;
`ClickRepairEditing.js` preflights scope union and the 64-mask budget before
`SoundAdjustmentDraft` accepts one undoable edit. Global enabled and bypassed local
DeClick settings require review in Effects. Parameters and existing masks are preserved.

DeClick masks use a preallocated dry-delay ring in `EffectProcessingChain`; dry, wet
and Original anchors share the same latency through playback, seek/reset and export.
Project persistence uses the existing effect-mask graph. Opt-in `ECHO_DEBUG_CLICK_REPAIR`
with the independent-editor fixture/report variables runs `ClickRepairSmoke.qml`,
including original/adjusted playback, atomic undo/redo, portable save and export/reopen.
Focused tests: `echo-click-analysis-test`, `echo-click-analysis-controller-test`,
`echo-effect-processing-chain-test`, `tests/click_repair_contract.mjs`, and
`tests/qml/tst_ClickRepair.qml`.

### Source disclosures

`SourceDisclosureDialog.qml` owns explicit source-range declarations; `SourceDisclosureBadge.qml`
shows them on cards, Tape, retained source references, the editor and arrangement clips/inspector. `SourceDisclosure.js`
owns the Tape eligibility rule. Memory/material membership stays independent. Unmarked sources
are unknown, not certified recordings. Generated additions and reconstructed speech are excluded
from Tape by default; users can include them except in Original Tape. Filtering removes whole
items and never changes a retained mix. AI processing alone does not exclude a sound.

`desktop_source_disclosure.cpp` forwards bounded declarations over CXX; the Rust domain validates
Original coordinates, the Catalog appends compare-and-swap revisions bound to the source hash,
and the session projects source summaries. Labels are independent of DSP undo. Portable projects
carry their history. Mix labels follow audible references in the retained assembly revision,
conservatively including any disclosed interval in a referenced source. This is not an exact
mapping of generated samples after cropping or effects. Exports freeze declarations in Catalog
provenance and embed a compact source-kind declaration in standalone WAV/FLAC files.

The disclosure editor records user declarations on imported audio; it does not infer their
origin automatically. `ECHO_DEBUG_SOURCE_DISCLOSURE` with the independent-editor fixture/report
variables runs `SourceDisclosureSmoke.qml` through labeling, portable save/reopen and export.
With a Library fixture and `ECHO_DEBUG_MEMORY_REPORT`, the same owner verifies Tape scope
filters and stopping playback when the active generated source is excluded.
Focused contracts live in domain/catalog/session `source_disclosure/tests.rs`,
`tests/source_disclosure_contract.mjs` and `tests/qml/tst_SourceDisclosure.qml`.

`GeneratedAudioController` owns at most three temporary candidates per generation kind,
including exact result selection, asynchronous generation/admission and file lifetime.
`GeneratedAudioDialog.qml` tracks audition per candidate and requires it before keeping.
`GeneratedMaterialMenu.qml` exposes sound effects, music backgrounds and narration.
Sound effects use the distinct `audio.generate_sound` intent, 1–30 seconds, an explicit seed
and at most 500 prompt characters. Localized Chinese/English presets describe rain, room tone, footsteps, a
door and traffic; music presets cover piano, synth pads and acoustic guitar.
The explicit model choice routes Small-SFX or Small-Music without substituting deployments.
Music receipts retain their own `music` category; absent choice in old sound receipts still
means Small-SFX. Open Small remains hidden until authorized local execution is verified.
This workflow does not promise seamless loops. `prepare_sound_material_prompt` uses Infer's
explicit versioned helper: English passes through; Chinese/mixed descriptions use one faithful
local Qwen3.5 4B text Job before audio. The controller caches up to four preparations per dialog,
keyed by whitespace-normalized original and endpoint; seed, model and duration retries reuse it.
New generations and cache reuse call `validate_for_generation`; legacy preparation receipts remain
readable but cannot start new audio. The SDK rejects common exclusion changes, without claiming
complete semantic equivalence; explicit audition and acceptance still apply.
Preparation failures never submit audio. Stop retains existing candidates; a task already submitted
may finish, but its result is discarded. Close clears candidates and prompt preparations.
Schema 3 receipts retain original/effective prompts, rules, text Job and sound Job. Schema 1 narration
and schema 2 sound receipts stay readable. `SourceDisclosureDialog` exposes the preparation record.
Core `generated_audio` stages immutable WAV bytes and mandatory typed receipts; Catalog
validates duration, prompt, seed and generation kind before accepting the material.
Changing the input applies to the next generation; accepting keeps the selected audio and
its generation record. Unselected candidates stay outside the catalog and are discarded on close.
`generated_audio_controller_test.cpp` covers lifecycle failures and exact acceptance;
`ECHO_NARRATION_LIVE_ROOT` opts into local Infer generation and muted device playback using
a fresh caller-owned catalog directory. `ECHO_SOUND_EFFECT_LIVE_ROOT` runs the same selection,
playback and acceptance contract against the local sound model;
`ECHO_SOUND_MATERIAL_MODEL=stable_audio_3_small_music` selects the music path. These integration modes need
the normal GUI event loop. Neither mode touches the user’s existing sound library.
`ECHO_GENERATION_PROMPT_A/B` and `ECHO_GENERATION_SECONDS` set focused bilingual fixtures;
identical prompts verify preparation reuse across seeds. The opt-in public contract
`crates/echo-core/tests/infer_audio_routes_contract.rs` uses `ECHO_ROUTE_LIVE_ROOT` to verify
speech, transcription, alignment, events, both embedding families and summary routing with synthetic audio.

Audio exports carry the source-kind union in a bounded `echo.source-disclosure.v1` container
comment (WAV LIST/INFO/ICMT or FLAC comment). `echo-domain::portable_disclosure` owns that
schema; native `export_metadata` only transports bounded comment bytes. The render worker
captures labels before encoding, and publication checks the same union inside the Catalog
transaction. Batch recovery retains that captured comment; it never relabels an old file from
current state. An export-record failure is not shown as completed delivery. Imported comments
project as whole-file `embedded_export` declarations until a user revision overrides them.
Native encoder tests prove metadata round trips without changing PCM; private import tests
exercise the actual FFmpeg probe and Catalog projection.

The packaged disclosure workflow also covers WAV16/WAV24/FLAC batches, assembly mixdown,
rendered working-copy delivery and file reimport, with gain, channel polarity and spectral
repair combined. Batch snapshots include every playback projection input; omitted optional
values remain absent so projection defaults retain their meaning.

Offline render accepts the playback contract's zero end as the remaining source duration.
This keeps frozen working-copy spectral erasure and delivery usable without reapplying the
original adjustment chain; invalid or empty resolved ranges still fail validation.

`cmake/build_rust_bridge.py` selects the header directory reported by the successful
Cargo invocation that produced the linked static library, including fresh-cache builds.
Historical test/lint output variants do not affect that selection. Missing or ambiguous
artifact identity stops the build before header synchronization. `tests/cxxbridge_headers_contract.py`
covers stale-cache coexistence, fresh artifact reuse, failed builds and missing headers.


Offline delivery checks its resolved destination against all Catalog Originals before
rendering and again before atomic publication. This includes spectral working copies,
mixdowns, other project materials and symlink aliases. Ordinary prior export files remain
replaceable. `render_exports/tests.rs` covers path identity without writing audio, and
`SourceDisclosureSmoke.qml` exercises the packaged working-copy rejection and retry path.
This preflight is not a cross-process file-system transaction; cooperating writers still
need a shared ownership protocol to eliminate a concurrent path/import race.

## Private single-source stdio tool

The production desktop executable also supports a headless, ordered JSON-lines
entry before GUI/preferences/background-worker initialization:

```sh
Echo --editor-stdio --capabilities
Echo --editor-stdio --input /absolute/path/source.wav
Echo --editor-stdio --resume-tool /absolute/path/IndependentEditor-Tools/SESSION_UUID
Echo --editor-stdio --project /absolute/path/human-saved.echo --project-hash EXACT_BLAKE3
```

The standalone `--capabilities` mode emits one capabilities object and exits
without importing audio or creating a session. Other startup modes emit one
`ready` object with a typed `snapshot`, then one JSON response per line. `capabilities`, `snapshot`, and `quit` take only `command`. `preview` takes
`base`, `gain_centibels`, optional `trim`/`fades`, `low_cut_hertz`/`equalizer`/`segments` and
optional `timeout_ms`; `apply` takes `request_key`, `base`, `gain_centibels` and
the same optional edit controls; `export` takes `request_key`, `base`, absolute
`destination` ending in `.wav`, and optional `timeout_ms`. Copy the complete
snapshot `base`: session ID, asset ID, source BLAKE3, adjustment revision and full
graph BLAKE3. Gain is absolute, -2400 through 1200 centibels. Unknown/duplicate
fields and requests over 65536 bytes are rejected. The default deadline is
30000 ms, valid range 1–30000. Rendering is synchronous; there is no live cancel
command. A deadline is checked cooperatively during rendering and before file
publication, not a hard process-wide wall-clock budget for source hashing.

A new tool session imports exactly the explicit file, hashes the private Original,
and runs no Library scans or inference. Resume only accepts a tool-marked child
of the dedicated `IndependentEditor-Tools` home at the current Catalog schema and takes
`session.lock` before writing. It never attaches an existing ordinary GUI session
or observes GUI drafts. Each snapshot/new mutation checks the actual private
source bytes; render completion checks again. The tool home is a sibling of GUI recovery storage, so GUI clean-close cannot
delete its receipts. Normal exit keeps the session and
receipts. The saved single-source contract supports absolute gain with optional source trim, edge fades, low cut and six-band EQ.

`trim` is `{"start_millis":600,"end_millis":3400}` in absolute **Original**
coordinates, independent of the current trim and the source sample rate. `fades`
is `{"in_millis":250,"out_millis":400}` at the retained source window boundaries; existing
fade curves are preserved. Omitted trim/fades keep their saved values. Submit a
shorter trim and shorter fades together when the old fades would not fit.
An empty/out-of-source trim or overlapping fades rejects the complete request
without changing its revision. Trim changes to an authored segmented timeline require an explicit complete
`segments` replacement in the same request; omission preserves rows and rejects
incompatible coverage. Masks and freeze anchors remain validated and preserved.
The [CLI segment contract](../echo-cli/README.md#headless-editing) defines all nine
required fields, named states/curves, Original coordinates, hidden/muted/gap
duration semantics and the 128-row bound shared by both hosts. Qt projects the
actual proposed rows for preview before they are saved. Native SourceEditPlan
remains the executor; publication checks proposed duration and persists bounded
128 KiB receipts for restart recovery. Historical jobs without segments keep
their saved/identity projection semantics.

A `base_conflict` response includes a newly byte-verified `current_base` when
available and a recovery hint. Read the current snapshot, preview against it,
and use a new request key for a new edit; the service never rebases automatically.
Old gain-only canonical request bytes and receipts remain compatible.
Independent PCM24 renders use the production encoder's triangular dither, so
identical processing can differ at quantization bits; do not interpret different
file hashes alone as a different edit. A matching export request-key retry returns
the same durable receipt and original artifact identity without re-rendering.

Preview creates a real native 48 kHz stereo PCM24 WAV in the rebuildable session
cache, with no authored revision. Apply preserves every other graph field and
commits its CAS, append and receipt together. Matching request-key/hash retries
return the original receipt before checking today's base, even after later
revisions; a key with different canonical request content is rejected. Request
keys are 1–96 ASCII letters, digits, hyphens or underscores.

Export uses the same native engine/projection as desktop rendering. A verified,
synced sibling candidate and durable prepared receipt precede an atomic hard-link
publication; an existing file/symlink is never replaced and there is no overwrite
fallback. Success includes an actual export ID, byte hash and audio evidence.
Final provenance and the final receipt commit together. After a publication
failure the response distinguishes `published_unrecorded` from
`prepared_unresolved`, retains the candidate, and blocks later edits/exports.
Retry the **same export request** to recover. An existing target is recognized
only when it still shares the candidate's file identity and expected bytes;
same bytes alone are insufficient. If proof is missing or a foreign target
occupies the name, the tool preserves both files and reports the unresolved
state. Non-Unix recovery of an already-published pending file fails closed until
a portable file-identity implementation is available. Resume requires a quiescent rollback-journal Catalog. A hot rollback journal or
WAL/SHM sidecar returns `session_recovery_required` without automatic SQLite
recovery; arbitrary termination inside a database transaction is not covered by
the prepared-export retry contract. Power-loss durability and
uncooperative external changes to the private Catalog are not certified.

`editor_stdio.cpp` owns transport, private root and lock; `editor_tool_render.cpp`
uses the existing `AudioExporter`, `PlaybackAdjustmentProjection` and Qt byte
sink. `desktop_editor_tools.cpp` is the thin bridge adapter. This does not extend
`echo-cli edit inspect` into a renderer or expose the private session service as
an unrestricted public API.

The stdio `export` now accepts the same optional delivery `profile` as
`echo-cli edit run`: WAV PCM16/PCM24/float32, FLAC24, MP3 and M4A AAC;
44100/48000/96000 Hz (lossy: 44100/48000), mono/stereo, and lossy
128/192/256/320 kbps. Defaults remain WAV PCM24/48000/stereo, with 192 kbps for
lossy formats. Discovery reports actual linked encoder presence; invalid profiles
or missing encoders reject before publication. `editor_tool_render.cpp` maps the
strict shared DTO through the existing `AudioExportOptions::profile`, never a
parallel encoding policy. DSP stays 48 kHz stereo; delivery conversion follows it.
Lossy frames/loudness/true peak describe encoding-input PCM. Profile, actual
codec/container/precision and rate/channels join the existing verified candidate,
provenance and retained recovery flow; omission preserves old canonical requests
and pending jobs. Preview stays canonical and rejects delivery settings.
See the [CLI contract](../../apps/echo-cli/README.md) and
[`test_headless_delivery.py`](../../scripts/test_headless_delivery.py) for exact
fields and an actual Qt/CLI comparison using short synthetic audio.

`handoff` takes `request_key`, the exact saved `base`, and an absolute new
`.echo` `destination` outside the tool session. It creates an **independent
saved project copy** for `Echo --project /path/copy.echo`; it does not open a GUI
or transfer the live tool root. The copy preserves Original media, adjustment
history and source declarations. Its tool identity, receipts and pending markers
are removed and the candidate database is compacted; `cache/tool-previews` is
excluded while other project resources are retained. The source media, graph and existing receipts stay intact; only the handoff
receipt is added. The tool session can continue independently afterward. Human edits do not
flow back automatically.

The unsanitized backup stays in the private tool root through metadata removal
and compaction; only sanitized bytes enter the destination directory.
Handoff uses durable request receipts and candidate file-identity recovery with
the same no-clobber policy as audio delivery. A pending handoff blocks further
edits/exports; retry the same handoff request to finish registration. Packaging
is a synchronous streaming file operation with no asynchronous cancel command.
The existing quiescent-Catalog and Unix pending-file recovery limits still apply.

The actual executable contract can be reproduced with synthetic audio only:

```sh
python3 scripts/test_editor_stdio.py --app /path/to/Echo.app/Contents/MacOS/Echo --output /new/empty/evidence-directory
python3 scripts/test_editor_stdio_handoff.py --app /path/to/Echo.app/Contents/MacOS/Echo --output /another/empty/evidence-directory --gui
```

The script preserves JSON transcripts, artifact identity and timing samples. It
injects a named SQLite failure trigger only in its own synthetic Catalog to
exercise a real published-file/provenance failure and new-process recovery.


### Audio material editing stage

The `--project ... --project-hash ...` startup imports one explicitly selected,
saved `.echo` version into a **new tool-owned session**. The BLAKE3 is over exact
project file bytes. Copying and hashing happen through one file handle into a
private staging file; extraction only consumes that verified copy. A concurrent
GUI atomic Save cannot mix versions. A hash mismatch returns
`project_hash_conflict`; it never silently selects the newer file. Current Catalog
schema and quiescent storage are required. Journal/WAL/SHM state returns
`project_recovery_required` untouched. Exactly one source and no assembly history
(including archived assemblies) are supported. Any private tool metadata in the
package is rejected with `unsupported_project_scope`, rather than inheriting old
retry authority. Complete saved graph, history, media and disclosures are retained.

`ready.snapshot.input_project_hash_blake3` and later snapshots carry the durable
input identity; audio-file intake returns null. The new session ID and input hash
commit together. Save the returned `session_root` before issuing mutations, then
use `--resume-tool` after closing or losing the process. Moving the input `.echo`
after successful intake does not affect that session. Repeating `--project`
creates another session; startup is not a cross-session idempotency operation.
An interrupted startup can leave an incomplete private root; automatic orphan
cleanup and power-loss certification are outside this contract.

A consumer such as Shape owns the creative-stage binding and acceptance:

1. Pin its input Artifact revision, exact audio content hash, operator draft and
   adapter capability/version. Materialize only the selected audio into `--input`.
2. AI or deterministic controls call `preview`/`apply` with Echo's complete base.
   For human continuation, `handoff` publishes a `.echo` copy, then the normal
   `Echo --project` window edits it. The human explicitly saves a selected file.
3. Pin that saved file's BLAKE3 and start the new `--project` tool session. Verify
   its `input_project_hash_blake3`, source content identity and expected scope.
   The original tool session's base is not valid in this new session.
4. Export with a new request key and destination. Keep the exact request, complete
   receipt, output bytes/digest/audio evidence and the consumer's input/draft
   binding. On retry, resume the same tool root and replay the same request.
   A matching receipt can describe an earlier base after later Echo edits.
5. Present a Candidate. Only explicit consumer acceptance advances its accepted
   revision and downstream inputs, with both input-head and operator-draft CAS.
   If either changed, preserve the Candidate for review and reject stale acceptance.
   Repeated returns must refer to the same recorded Candidate/acceptance, not
   silently create another accepted version.

Closing Echo, saving a project or finishing a render does not itself accept the
Candidate. Cancelling the consumer stage leaves its accepted head/downstream
unchanged and stops further requests. If a synchronous export has already been
sent, drain and retain its durable outcome; do not treat a late success as acceptance.
Render deadlines support bounded cooperative cancellation. Process killing during
a Catalog transaction can leave unsupported recovery sidecars; it is not the
normal cancel mechanism. Reopen a saved `.echo` for human work, or the recorded
tool root for receipt recovery. An unsaved GUI draft cannot be imported.

The current output contract is 48 kHz stereo PCM24 WAV. Consumers supporting only
PCM16 need explicit format support or a separately evidenced conversion; relabeling
PCM24 as PCM16 is invalid. Echo does not implement the consumer's Candidate store,
acceptance ledger, downstream invalidation or a return event from the GUI.

Focused real-process validation, with optional isolated offscreen GUI continuation:

```sh
python3 -B scripts/test_editor_stdio_project_input.py --app /path/to/Echo --output /empty/evidence
python3 -B scripts/test_editor_stdio_project_input.py --app /path/to/Echo --output /another/empty/evidence --gui --blake3-command /path/to/b3sum
```

The script uses only synthetic audio and production services. It checks project
hash conflicts, new identity, exclusive ownership, stale bases, render cancellation,
close/reopen after moving the input project, repeated return after later edits,
Original protection and rendered PCM against the saved GUI/native result. Shape
acceptance is a separate consumer validation, not implied by this Echo test.


### Discover, validate, preview, then apply

An AI caller can first run `Echo --editor-stdio --capabilities` without choosing
audio. `parameter_contracts` states types, bounds, units, omission behavior and
retry rules; `command_contracts` lists required/optional fields and side effects.
The historical field name `gain_centibels` uses **100 integer units per dB** in
Echo's DSP: `-600` means `-6 dB`, and the allowed range is `-24` through `+12 dB`.
The existing wire name and numeric behavior are unchanged. No model, account,
Library, audio device or rendering session is required for discovery.

`snapshot.edit_context` contains `current_controls` shaped like edit requests,
source duration, whether the saved timeline supports changing trim, the current
fade-sum limit and pending-publication state. Saved masks, freeze anchors and
other effects can further restrict edits: always validate the complete proposal.
The fade-sum limit shown applies to the **current** trim; submit new trim/fades
together when changing both. Omitted controls preserve their saved values.

`validate` accepts `base`, `gain_centibels` and optional `trim`/`fades`,
`low_cut_hertz`, `equalizer` and `segments`. It checks
the actual Original bytes, complete base, pending publication and the same graph
constraints as preview/apply, then returns `controls`,
`proposed_graph_hash_blake3`, `planned_output_duration_millis`,
`would_change_graph`, `authored_revision_appended:false` and `render_checked:false`.
It creates no audio/cache/receipt/revision. Its success does not prove a native
processor is available, certify audio quality, or replace listening to a preview.

The real `preview` response now includes `proposed_graph_hash_blake3`. Copy it
to optional `apply.expected_graph_hash_blake3` to bind submission to the same
complete processing graph. Changed parameters produce `reviewed_graph_conflict`
without appending a revision or consuming the key. A changed saved base still
produces `base_conflict`. This hash describes processing intent, not proof that
someone listened, and differs from the rendered file's `output_hash_blake3`.

For a JSON-lines client with `send` and the initial `ready` object:

```python
edit = {
    "base": ready["snapshot"]["base"],
    "gain_centibels": -600,
    "trim": {"start_millis": 600, "end_millis": 3400},
    "fades": {"in_millis": 250, "out_millis": 400},
}
plan = send({"command": "validate", **edit})
assert plan["ok"]
preview = send({"command": "preview", **edit})
assert preview["ok"]
assert preview["proposed_graph_hash_blake3"] == plan["proposed_graph_hash_blake3"]
# Review preview.output_path before explicitly committing.
saved = send({"command": "apply", "request_key": "reviewed-edit-1", **edit,
              "expected_graph_hash_blake3": preview["proposed_graph_hash_blake3"]})
assert saved["ok"]
```

Persist the complete guarded apply request for retry. Adding/removing/changing
the optional guard changes that request's canonical identity; retry the original
request, not a reconstructed variant. Old callers omitting the field retain
their old request bytes and behavior. Exact receipt replay still returns the
original accepted result after later edits; query snapshot for today's state.

To reverse a **known gain/trim/fades change**, retain the earlier controls, read
the current base, validate the earlier controls against it, review as needed,
then apply with a new key and matching graph hash. Undo is another explicit CAS
edit and preserves history. This does not implement arbitrary saved-history
restoration or discard unseen human edits. After GUI continuation, use the
newly imported saved project's snapshot and review its current controls first.

The focused synthetic workflow covers capability discovery with no session
creation, invalid inputs with no writes, actual preview/plan agreement, parameter
drift rejection, human save/AI resume, explicit reversal/redo of a known edit,
native output comparison and durable retries after reopening:

```sh
python3 -B scripts/test_editor_stdio_ai_flow.py --app /path/to/Echo --output /empty/evidence --blake3-command /path/to/b3sum
```

It uses isolated offscreen Qt profiles and the production native renderer, with
inference disabled. It does not test physical devices, Shape acceptance or model
quality and makes no performance benchmark claim.


The shared stdio tool also supports reviewed low-cut and complete six-band EQ
edits. Both Qt and CLI job adapters project these parameters into the existing
AudioExporter adjustment, including proposals that differ from the saved graph.
Snapshots expose the saved tone controls; omission preserves them. Hz, Q/100 and
gain/100 units and the strict six-band schema are documented in the
[CLI contract](../echo-cli/README.md#headless-editing). This adds no GUI draft
attachment or inference path and leaves other native effects under their owners.
