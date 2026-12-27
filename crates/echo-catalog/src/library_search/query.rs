use std::collections::{BTreeMap, BTreeSet};

use crate::search::segment_cjk;

// A finite query stays well below SQLite's expression and parameter limits
// and bounds per-passage ranking during long-recording lookup.
const MAX_QUERY_CHARS: usize = 240;
const MAX_TERMS: usize = 10;

const ENGLISH_GLUE: &[&str] = &[
    "a",
    "an",
    "about",
    "at",
    "can",
    "did",
    "find",
    "for",
    "i",
    "in",
    "last",
    "me",
    "of",
    "on",
    "show",
    "the",
    "we",
    "what",
    "when",
    "where",
    "which",
    "with",
    "and",
    "or",
    "discussed",
    "discussing",
    "talked",
    "mentioned",
    "meeting",
    "recording",
];
const CHINESE_GLUE: &[&str] = &[
    "能不能找到",
    "帮我找一下",
    "帮我找",
    "找一下",
    "那场会议",
    "那次会议",
    "哪次会议",
    "哪场会议",
    "哪段录音",
    "哪次会",
    "哪场会",
    "那次会",
    "的会议",
    "的录音",
    "什么时候",
    "关于",
    "提到过",
    "提到的",
    "讨论过",
    "讨论了",
    "聊过",
    "聊到",
    "说过",
    "提到",
    "讨论",
    "那段",
    "哪段",
];
const CONCEPTS: &[&[&str]] = &[
    &["预算", "经费", "budget", "funding"],
    &["续约", "续签", "renewal", "renew"],
    &[
        "延期",
        "延后",
        "推迟",
        "往后挪",
        "postpone",
        "delay",
        "reschedule",
    ],
    &["上线", "发布", "launch", "rollout"],
    &["交付", "delivery", "deliverable"],
    &["报价", "价格", "quotation", "pricing"],
    &["风险", "risk", "risks"],
    &["行动项", "待办", "action items", "follow up"],
    &["会议", "例会", "meeting", "sync"],
];

/// Ordered strengths used for both FTS recall and local evidence ranking.
#[derive(Debug, Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
pub enum MatchQuality {
    Related = 1,
    Words = 2,
    Phrase = 3,
}

/// A bounded Library query. Its text is transient and never recorded.
#[derive(Debug, Clone)]
pub struct SearchQuery {
    phrase: String,
    terms: Vec<String>,
}

impl SearchQuery {
    #[must_use]
    pub fn new(text: &str) -> Self {
        let bounded = text
            .trim()
            .chars()
            .take(MAX_QUERY_CHARS)
            .collect::<String>();
        let phrase = normalize(&bounded);
        let mut keywords = phrase.clone();
        for glue in CHINESE_GLUE {
            keywords = keywords.replace(glue, " ");
        }
        let mut seen = BTreeSet::new();
        let mut terms = words(&keywords)
            .flat_map(split_chinese_concepts)
            .map(trim_chinese_connectors)
            .filter(|word| !word.is_empty() && !ENGLISH_GLUE.contains(word))
            .filter(|word| seen.insert((*word).to_owned()))
            .take(MAX_TERMS)
            .map(str::to_owned)
            .collect::<Vec<_>>();
        if terms.is_empty() {
            terms.extend(words(&phrase).take(MAX_TERMS).map(str::to_owned));
        }
        Self { phrase, terms }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }

    pub(super) fn expressions(&self) -> Vec<(MatchQuality, String)> {
        if self.is_empty() {
            return Vec::new();
        }
        let phrase = self.fts_phrase();
        let words = self
            .terms
            .iter()
            .map(|term| quoted(term))
            .collect::<Vec<_>>()
            .join(" AND ");
        let related = self.related_expression(&BTreeMap::new());
        let mut expressions = vec![(MatchQuality::Phrase, phrase.clone())];
        if words != phrase {
            expressions.push((MatchQuality::Words, words.clone()));
        }
        if related != words {
            expressions.push((MatchQuality::Related, related));
        }
        expressions
    }

    pub(super) fn typo_words(&self) -> impl Iterator<Item = &str> {
        self.terms
            .iter()
            .map(String::as_str)
            .filter(|term| typo_word(term))
    }

    pub(super) fn corrected_expression(
        &self,
        fixes: &BTreeMap<&str, Vec<String>>,
    ) -> Option<String> {
        (!fixes.is_empty()).then(|| self.related_expression(fixes))
    }

    fn fts_phrase(&self) -> String {
        // Older indexes preserve adjacency across the Latin/CJK boundary.
        // Search both spaced and joined spellings without rebuilding the catalog.
        if !self.phrase.chars().any(is_cjk)
            || !self
                .phrase
                .chars()
                .any(|c| c.is_alphanumeric() && !is_cjk(c))
        {
            return quoted(&self.phrase);
        }
        let terms = words(&self.phrase).collect::<Vec<_>>();
        let spaced = terms.join(" ");
        let mut joined = String::new();
        for (index, term) in terms.iter().enumerate() {
            if index > 0 && term.starts_with(is_cjk) == terms[index - 1].starts_with(is_cjk) {
                joined.push(' ');
            }
            joined.push_str(term);
        }
        let phrases = [&self.phrase, &spaced, &joined]
            .into_iter()
            .map(|text| quoted(text))
            .collect::<BTreeSet<_>>();
        format!("({})", phrases.into_iter().collect::<Vec<_>>().join(" OR "))
    }

    fn related_expression(&self, fixes: &BTreeMap<&str, Vec<String>>) -> String {
        self.terms
            .iter()
            .map(|term| {
                let mut alternatives = vec![quoted(term)];
                alternatives.extend(concept_alternatives(term).map(quoted));
                if prefix_word(term) {
                    alternatives.push(format!("{}*", quoted(term)));
                }
                if let Some((first, last)) = chinese_anchors(term) {
                    alternatives.push(format!("({} AND {})", quoted(first), quoted(last)));
                }
                if let Some(variants) = fixes.get(term.as_str()) {
                    alternatives.extend(variants.iter().map(|word| quoted(word)));
                }
                if alternatives.len() == 1 {
                    alternatives.pop().unwrap_or_default()
                } else {
                    format!("({})", alternatives.join(" OR "))
                }
            })
            .collect::<Vec<_>>()
            .join(" AND ")
    }

    /// Returns an ordered strength for an actual passage of text. A single
    /// matching word from a longer query is usable only when it covers at
    /// least half of the query. Unrelated characters never anchor a timestamp.
    #[must_use]
    pub fn passage_score(&self, text: &str) -> usize {
        self.score_passage(text).1
    }

    /// Checks for all query terms in one passage, including index-supported spelling variants.
    #[must_use]
    pub fn all_terms_in_passage(&self, text: &str) -> bool {
        !self.is_empty() && self.score_passage(text).0 == self.terms.len()
    }

    fn score_passage(&self, text: &str) -> (usize, usize) {
        if self.is_empty() {
            return (0, 0);
        }
        let text = normalize(text);
        if contains_term(&text, &self.phrase) {
            return (self.terms.len(), MAX_TERMS * 8);
        }
        let mut matched = 0;
        let mut score = 0;
        for term in &self.terms {
            let strength = if contains_term(&text, term) {
                4
            } else if concept_alternatives(term).any(|variant| contains_term(&text, variant))
                || chinese_anchors(term).is_some_and(|(a, b)| text.contains(a) && text.contains(b))
            {
                2
            } else {
                usize::from(
                    prefix_word(term)
                        && words(&text).any(|word| {
                            word.starts_with(term) || (typo_word(term) && one_edit_away(term, word))
                        }),
                )
            };
            matched += usize::from(strength != 0);
            score += strength;
        }
        if matched < self.terms.len().div_ceil(2) {
            return (matched, 0);
        }
        // Prefer broader coverage before exactness among individual words.
        (matched, matched * 5 + score)
    }
}

fn normalize(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            let ascii = if ('\u{ff01}'..='\u{ff5e}').contains(&c) {
                char::from_u32(u32::from(c) - 0xfee0).unwrap_or(c)
            } else {
                c
            };
            ascii.to_lowercase()
        })
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    // Input is normalized here. Keep an intact Chinese run so a two-character
    // word never becomes a match made from unrelated single characters.
    let mut cursor = 0;
    std::iter::from_fn(move || {
        let start = cursor + text.get(cursor..)?.find(|c: char| c.is_alphanumeric())?;
        let rest = &text[start..];
        let cjk = rest.chars().next().is_some_and(is_cjk);
        let end = rest
            .find(|c: char| !c.is_alphanumeric() || is_cjk(c) != cjk)
            .unwrap_or(rest.len());
        cursor = start + end;
        Some(&text[start..cursor])
    })
}

fn trim_chinese_connectors(text: &str) -> &str {
    let text = text.trim_end_matches(['的', '吗', '呢', '里']);
    if text.chars().count() > 3 {
        text.trim_start_matches(['和', '跟', '与'])
    } else {
        text
    }
}

fn split_chinese_concepts(word: &str) -> Vec<&str> {
    if !word.chars().all(is_cjk) {
        return vec![word];
    }
    let mut rest = word;
    let mut terms = Vec::new();
    while let Some((offset, term)) = CONCEPTS
        .iter()
        .flat_map(|group| group.iter().copied())
        .filter(|concept| concept.chars().all(is_cjk))
        .filter_map(|concept| rest.find(concept).map(|offset| (offset, concept)))
        .min_by_key(|(offset, concept)| (*offset, std::cmp::Reverse(concept.len())))
    {
        let prefix = trim_chinese_connectors(&rest[..offset]);
        if prefix.chars().count() >= 2 {
            terms.push(prefix);
        }
        terms.push(&rest[offset..offset + term.len()]);
        rest = &rest[offset + term.len()..];
    }
    if terms.is_empty() || rest.chars().count() >= 2 {
        terms.push(rest);
    }
    terms
}

fn concept_alternatives(term: &str) -> impl Iterator<Item = &'static str> + use<'_> {
    CONCEPTS
        .iter()
        .find(|group| group.contains(&term))
        .into_iter()
        .flat_map(|group| group.iter().copied())
        .filter(move |alternative| *alternative != term)
}

fn chinese_anchors(term: &str) -> Option<(&str, &str)> {
    if !term.chars().all(is_cjk) {
        return None;
    }
    let offsets = term
        .char_indices()
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    // Require two independent phrase anchors even for a remembered line
    // with missing or misrecognized interior words.
    let width = match offsets.len() {
        0..=4 => return None,
        5..=7 => 2,
        _ => 3,
    };
    Some((
        &term[..offsets[width]],
        &term[offsets[offsets.len() - width]..],
    ))
}

fn prefix_word(term: &str) -> bool {
    term.len() >= 4 && term.bytes().all(|b| b.is_ascii_alphabetic())
}

fn typo_word(term: &str) -> bool {
    (5..=32).contains(&term.len()) && prefix_word(term)
}

fn contains_term(text: &str, term: &str) -> bool {
    text.match_indices(term).any(|(start, _)| {
        let prefix = text[..start].chars().next_back();
        let suffix = text[start + term.len()..].chars().next();
        let mut chars = term.chars();
        let starts_cjk = chars.next().is_some_and(is_cjk);
        let ends_cjk = chars.next_back().map_or(starts_cjk, is_cjk);
        (starts_cjk || prefix.is_none_or(|c| !c.is_alphanumeric() || is_cjk(c)))
            && (ends_cjk || suffix.is_none_or(|c| !c.is_alphanumeric() || is_cjk(c)))
    })
}

fn quoted(text: &str) -> String {
    format!("\"{}\"", segment_cjk(text).replace('"', "\"\""))
}

pub(super) fn one_edit_away(word: &str, candidate: &str) -> bool {
    if !candidate.bytes().all(|byte| byte.is_ascii_lowercase())
        || word.len().abs_diff(candidate.len()) > 1
    {
        return false;
    }
    let left = word.as_bytes();
    let right = candidate.as_bytes();
    let prefix = left.iter().zip(right).take_while(|(a, b)| a == b).count();
    match left.len().cmp(&right.len()) {
        std::cmp::Ordering::Less => left[prefix..] == right[prefix + 1..],
        std::cmp::Ordering::Greater => left[prefix + 1..] == right[prefix..],
        std::cmp::Ordering::Equal => {
            if prefix == left.len() {
                return false;
            }
            left[prefix + 1..] == right[prefix + 1..]
                || (prefix + 1 < left.len()
                    && left[prefix] == right[prefix + 1]
                    && left[prefix + 1] == right[prefix]
                    && left[prefix + 2..] == right[prefix + 2..])
        }
    }
}

pub(super) fn display_snippet(snippet: &str) -> String {
    // The stored FTS text separates Chinese characters for SQLite's tokenizer.
    // Undo those presentation-only spaces without discarding punctuation.
    let mut result = String::new();
    let mut pending_space = false;
    let mut previous_cjk = false;
    for character in snippet.chars() {
        if character.is_whitespace() {
            pending_space = true;
            continue;
        }
        if pending_space && !result.is_empty() && !(previous_cjk && is_cjk(character)) {
            result.push(' ');
        }
        pending_space = false;
        previous_cjk = is_cjk(character);
        result.push(character);
    }
    result
}

fn is_cjk(character: char) -> bool {
    crate::search::is_cjk(character)
}

#[cfg(test)]
mod tests;
