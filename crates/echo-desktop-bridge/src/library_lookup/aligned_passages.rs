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
    accepted
        .into_iter()
        .map(|window| {
            let mut text = String::new();
            for item in &items[window.start_index..=window.last_index] {
                append_word(&mut text, &item.text);
            }
            (window.start, excerpt(&text))
        })
        .collect()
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
