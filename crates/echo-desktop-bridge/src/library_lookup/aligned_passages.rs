//! Refines a transcript hit inside a long ASR utterance using accepted alignment items.

use echo_catalog::SearchQuery;
use echo_core::AlignmentItem;

use super::{MAX_PASSAGES, excerpt, time_millis};

const WINDOW_ITEMS: usize = 24;
const WINDOW_SECONDS: f64 = 12.0;
const MAX_PAUSE_SECONDS: f64 = 2.0;

#[derive(Debug)]
struct Window {
    score: usize,
    start: u64,
    start_index: usize,
    last_index: usize,
}

/// Resolve the first word of a verbatim quote, using proximity for repeated phrases.
pub(super) fn quote_start(
    transcript: &str,
    aligned_text: &str,
    items: &[AlignmentItem],
    quote: &str,
    near: u64,
    duration: Option<i64>,
) -> Option<u64> {
    if !strip_punctuation(transcript).eq(strip_punctuation(aligned_text)) {
        return None;
    }
    let mut text = String::new();
    let mut offsets = Vec::with_capacity(items.len());
    for item in items {
        let start = text.len();
        text.extend(strip_punctuation(&item.text));
        if text.len() > start {
            offsets.push((start, item.start));
        }
    }
    if !text.chars().eq(strip_punctuation(transcript)) {
        return None;
    }
    let quote = strip_punctuation(quote).collect::<String>();
    if quote.is_empty() {
        return None;
    }
    text.match_indices(&quote)
        .filter_map(|(offset, _)| {
            let index = offsets
                .partition_point(|(start, _)| *start <= offset)
                .checked_sub(1)?;
            time_millis(offsets[index].1, duration)
        })
        .min_by_key(|start| start.abs_diff(near))
}

pub(super) fn search(
    transcript_text: &str,
    aligned_text: &str,
    items: &[AlignmentItem],
    query: &SearchQuery,
    duration: Option<i64>,
) -> Vec<(u64, String)> {
    if !strip_punctuation(transcript_text).eq(strip_punctuation(aligned_text)) {
        return Vec::new();
    }
    let mut windows = Vec::<Window>::new();
    for (start_index, first) in items.iter().enumerate() {
        let Some(start) = time_millis(first.start, duration) else {
            continue;
        };
        let mut text = String::new();
        let mut last = start_index;
        let mut end = first.start;
        for (offset, item) in items[start_index..].iter().take(WINDOW_ITEMS).enumerate() {
            if !item.start.is_finite()
                || !item.end.is_finite()
                || item.end < item.start
                || item.start < first.start
                || item.start - end > MAX_PAUSE_SECONDS
                || item.end - first.start > WINDOW_SECONDS
            {
                break;
            }
            append_word(&mut text, &item.text);
            last = start_index + offset;
            end = item.end;
        }
        if end <= first.start {
            continue;
        }
        let score = query.passage_score(&text);
        if score == 0 {
            continue;
        }
        // A sliding window often contains the same phrase for several
        // consecutive starts. Keep the closest start that still has the
        // matching words, without generating repeated audition buttons.
        if windows.last().is_some_and(|previous| {
            previous.last_index >= start_index
                && previous.score <= score
                && previous.start_index + 1 == start_index
        }) {
            windows.pop();
        }
        windows.push(Window {
            score,
            start,
            start_index,
            last_index: last,
        });
    }
    windows.sort_unstable_by_key(|window| (std::cmp::Reverse(window.score), window.start));
    let mut accepted = Vec::<Window>::new();
    for window in windows {
        if accepted.iter().any(|existing| {
            window.start_index <= existing.last_index && existing.start_index <= window.last_index
        }) {
            continue;
        }
        accepted.push(window);
        if accepted.len() == MAX_PASSAGES {
            break;
        }
    }
    if accepted.is_empty() {
        return Vec::new();
    }
    let source_ranges = source_item_ranges(transcript_text, items);
    accepted
        .into_iter()
        .map(|window| {
            if let Some(text) = source_ranges.as_ref().and_then(|ranges| {
                source_excerpt(
                    transcript_text,
                    &ranges[window.start_index..=window.last_index],
                    query,
                    window.score,
                )
            }) {
                return (window.start, excerpt(text));
            }
            let mut text = String::new();
            for item in &items[window.start_index..=window.last_index] {
                append_word(&mut text, &item.text);
            }
            (window.start, excerpt(&text))
        })
        .collect()
}

type SourceRange = Option<(usize, usize)>;

// Match alignment items to the original transcript by position. Repeated words
// must recover punctuation from their own occurrence rather than the first hit.
fn source_item_ranges(transcript: &str, items: &[AlignmentItem]) -> Option<Vec<SourceRange>> {
    let mut chars = transcript
        .char_indices()
        .filter(|&(_, c)| c.is_alphanumeric())
        .flat_map(|(start, c)| {
            c.to_lowercase()
                .map(move |unit| (start, start + c.len_utf8(), unit))
        });
    let mut ranges = Vec::with_capacity(items.len());
    for item in items {
        let mut range: SourceRange = None;
        for unit in strip_punctuation(&item.text) {
            let (start, end, original) = chars.next()?;
            if unit != original {
                return None;
            }
            range = Some((range.map_or(start, |(first, _)| first), end));
        }
        ranges.push(range);
    }
    chars.next().is_none().then_some(ranges)
}

fn source_excerpt<'a>(
    transcript: &'a str,
    ranges: &[SourceRange],
    query: &SearchQuery,
    score: usize,
) -> Option<&'a str> {
    let (start, _) = ranges.iter().flatten().next()?;
    let (_, end) = ranges.iter().rev().flatten().next()?;
    let punctuation = |c: char| matches!(c, '.' | '!' | '?' | '。' | '！' | '？' | '”' | '’' | '"');
    let suffix = transcript[*end..].trim_start_matches(punctuation);
    let through = transcript.len() - suffix.len();
    let text = &transcript[*start..through];
    Some(
        text.match_indices(['.', '!', '?', '。', '！', '？'])
            .map(|(index, mark)| &text[..index + mark.len()])
            .find(|sentence| query.passage_score(sentence) >= score)
            .unwrap_or(text),
    )
}

fn strip_punctuation(text: &str) -> impl Iterator<Item = char> + '_ {
    text.chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(char::to_lowercase)
}

fn append_word(text: &mut String, word: &str) {
    let word = word.trim();
    if text
        .chars()
        .next_back()
        .zip(word.chars().next())
        .is_some_and(|(previous, next)| {
            previous.is_ascii_alphanumeric() && next.is_ascii_alphanumeric()
        })
    {
        text.push(' ');
    }
    text.push_str(word);
}

#[cfg(test)]
mod tests;
