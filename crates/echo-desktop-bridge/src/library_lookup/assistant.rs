//! A cancellable local search with bounded candidate collection and quote verification.

mod meeting_terms;

use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use echo_catalog::{
    Catalog, MatchQuality, SearchEvidence, SearchQuery, open_catalog, search_library_text,
};
use echo_core::{
    InferRuntimeClient, InferRuntimeConfig, SearchAssistantDecision, SearchAssistantExcerpt,
};

use super::{SearchTranscript, aligned_passages, read_search_transcript};
use crate::ffi::{
    LibraryAssistHitWire, LibraryAssistRoundWire, LibraryAssistSnapshotWire, LibraryPassageWire,
};
use meeting_terms::MeetingTerms;

const MAX_ROUNDS: u8 = 3;
const MAX_RECORDINGS: usize = 12;
const MAX_EXCERPTS: usize = 14;
const MAX_SEEDS: usize = 7;

/// One ephemeral search request. Cancellation prevents subsequent local calls.
#[derive(Debug, Default)]
pub struct LibraryAssistTask {
    cancel: AtomicBool,
    progress: Mutex<LibraryAssistSnapshotWire>,
}

#[must_use]
#[allow(clippy::unnecessary_box_returns)] // CXX constructs an owned task for its worker.
pub fn new_library_assist() -> Box<LibraryAssistTask> {
    Box::new(LibraryAssistTask::default())
}

impl LibraryAssistTask {
    /// Runs one request off the UI thread. Only the registered local text route sees excerpts.
    pub fn run(
        &self,
        catalog_path: &str,
        runtime_endpoint: &str,
        query: &str,
        scope: &[String],
        seeds: &[String],
    ) {
        if self.cancelled() {
            return;
        }
        let result = (|| {
            let catalog = open_catalog(Path::new(catalog_path)).map_err(|_| "search_catalog")?;
            let credential_path = echo_core::infer_runtime_credential_path()
                .map_err(|_| "search_local_credential")?;
            let client = InferRuntimeClient::new(InferRuntimeConfig {
                base_url: runtime_endpoint.to_owned(),
                credential_path,
            });
            self.search(&catalog, query, scope, seeds, |query, tried, excerpts| {
                client
                    .review_library_search(query, tried, excerpts)
                    .map_err(|error| error.code)
            })
        })();
        if self.cancelled() {
            return;
        }
        let mut snapshot = self.progress.lock().expect("library assist progress");
        match result {
            Ok(hits) => {
                snapshot.status = if hits.is_empty() {
                    "noEvidence"
                } else {
                    "found"
                }
                .to_owned();
                snapshot.hits = hits;
            }
            Err(problem) => {
                snapshot.status = "unavailable".to_owned();
                snapshot.problem = problem;
            }
        }
    }

    /// A copy of the current in-memory search state.
    #[must_use]
    pub fn snapshot(&self) -> LibraryAssistSnapshotWire {
        self.progress
            .lock()
            .expect("library assist progress")
            .clone()
    }

    /// Invalidate this request before another round can start.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Release);
    }

    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Acquire)
    }

    fn search(
        &self,
        catalog: &Catalog,
        query: &str,
        scope: &[String],
        seeds: &[String],
        review: impl Fn(
            &str,
            &[String],
            &[SearchAssistantExcerpt],
        ) -> Result<SearchAssistantDecision, String>,
    ) -> Result<Vec<LibraryAssistHitWire>, String> {
        if scope.is_empty() || SearchQuery::new(query).is_empty() {
            return Ok(Vec::new());
        }
        let mut corpus = Corpus {
            catalog,
            scope,
            seeds,
            transcripts: BTreeMap::new(),
        };
        let mut evidence = Vec::new();
        let mut names = BTreeSet::new();
        let mut tried = Vec::new();
        let mut terms = Vec::new();
        let query_clues = MeetingTerms::from_query(query);
        let mut searched = Vec::new();
        let mut reviewed = false;
        let mut output_problem = None;
        for round in 1..=MAX_ROUNDS {
            if self.cancelled() {
                return Ok(Vec::new());
            }
            {
                let mut snapshot = self.progress.lock().expect("library assist progress");
                snapshot.status = "running".to_owned();
                snapshot.round = round;
                snapshot.activity.push(LibraryAssistRoundWire {
                    terms: std::mem::take(&mut searched),
                    checked_passages: evidence.len().try_into().unwrap_or_default(),
                });
            }
            let context = model_context(&evidence);
            let decision = match review(query, &tried, &context) {
                Ok(decision) => Some(decision),
                Err(problem)
                    if matches!(
                        problem.as_str(),
                        "invalid_local_search_review_json"
                            | "invalid_local_search_review_count"
                            | "invalid_local_search_review_output"
                    ) =>
                {
                    output_problem = Some(problem);
                    None
                }
                Err(problem) if round == 1 && problem == "deadline_exceeded" => {
                    output_problem = Some(problem);
                    None
                }
                Err(problem) => return Err(problem),
            };
            if self.cancelled() {
                return Ok(Vec::new());
            }
            terms.clear();
            let mut proposed = Vec::new();
            if let Some(decision) = decision {
                reviewed |= round > 1;
                // Only names that actually appeared in the user's query can narrow matches.
                names.extend(decision.names.into_iter().filter(|name| {
                    query.to_lowercase().contains(&name.to_lowercase())
                        && !MeetingTerms::from_query(name).has_clues()
                }));
                proposed = decision.matches;
                terms = new_terms(decision.terms, query, &tried);
            }
            if round == 1 {
                let anchors = query_clues.anchors().map(str::to_owned).collect::<Vec<_>>();
                let mut keys = terms.clone();
                keys.push(query.to_owned());
                keys.extend(anchors);
                evidence = corpus.search_terms(&keys, &query_clues, self)?;
                tried.clone_from(&terms);
                searched = activity_terms(&terms, &evidence, query);
                continue;
            }
            let mut candidates = Verification::new(&evidence, &corpus, &query_clues, &names, query);
            for decision in &proposed {
                candidates.accept_model_match(decision);
            }
            // A malformed model answer carries no evidence. At the round limit
            // we can still report clauses that independently pass the source checks.
            if reviewed || round == MAX_ROUNDS {
                candidates.accept_supported_passages();
            }
            if !candidates.hits.is_empty() || round == MAX_ROUNDS || terms.is_empty() && reviewed {
                return if reviewed || !candidates.hits.is_empty() {
                    Ok(candidates.hits)
                } else {
                    Err(output_problem
                        .unwrap_or_else(|| "invalid_local_search_review_json".to_owned()))
                };
            }
            tried.extend(terms.iter().cloned());
            let mut updated = corpus.search_terms(&terms, &query_clues, self)?;
            searched = activity_terms(&terms, &updated, query);
            for old in evidence {
                merge_excerpt(&mut updated, old);
            }
            evidence = updated;
        }
        Ok(Vec::new())
    }
}

#[derive(Debug)]
struct Evidence {
    asset_id: String,
    passage: LibraryPassageWire,
    anchors: Vec<String>,
}

struct Corpus<'a> {
    catalog: &'a Catalog,
    scope: &'a [String],
    seeds: &'a [String],
    transcripts: BTreeMap<String, Option<SearchTranscript>>,
}

impl Corpus<'_> {
    fn load(&mut self, asset_id: &str) -> Result<Option<&SearchTranscript>, String> {
        if !self.transcripts.contains_key(asset_id) {
            let transcript = read_search_transcript(self.catalog, asset_id)?;
            self.transcripts.insert(asset_id.to_owned(), transcript);
        }
        Ok(self.transcripts.get(asset_id).and_then(Option::as_ref))
    }

    fn search_terms(
        &mut self,
        terms: &[String],
        clues: &MeetingTerms,
        task: &LibraryAssistTask,
    ) -> Result<Vec<Evidence>, String> {
        let lookups = terms
            .iter()
            .map(|term| SearchQuery::new(term))
            .collect::<Vec<_>>();
        let mut recordings = BTreeMap::<String, IndexedRecording>::new();
        for (index, query) in lookups.iter().enumerate() {
            if task.cancelled() {
                return Ok(Vec::new());
            }
            let results = self
                .catalog
                .with_transaction(|tx| search_library_text(tx, query, Some(self.scope), MAX_SEEDS))
                .map_err(|_| "search_text_index".to_owned())?;
            for hit in results
                .into_iter()
                .filter(|hit| hit.evidence == SearchEvidence::Transcript)
            {
                let recording = recordings.entry(hit.asset_id).or_default();
                recording.quality = recording.quality.max(Some(hit.quality));
                recording.lookups.push(index);
            }
        }
        let mut recordings = recordings.into_iter().collect::<Vec<_>>();
        recordings.sort_by_key(|(asset_id, found)| {
            (
                std::cmp::Reverse(found.lookups.len()),
                std::cmp::Reverse(found.quality),
                self.seeds
                    .iter()
                    .position(|seed| seed == asset_id)
                    .unwrap_or(usize::MAX),
            )
        });
        let mut evidence = Vec::new();
        let mut alternates = Vec::new();
        for (asset_id, found) in recordings.into_iter().take(MAX_RECORDINGS) {
            if task.cancelled() {
                return Ok(Vec::new());
            }
            let Some(transcript) = self.load(&asset_id)? else {
                continue;
            };
            let mut from_recording = Vec::new();
            for term in found.lookups {
                for passage in transcript.matching(&lookups[term]).into_iter().take(2) {
                    merge_excerpt(
                        &mut from_recording,
                        Evidence {
                            asset_id: asset_id.clone(),
                            passage: with_context(transcript, passage),
                            anchors: vec![terms[term].clone()],
                        },
                    );
                }
            }
            from_recording.sort_by_key(|item| {
                (
                    std::cmp::Reverse(clues.supports(&item.passage.text)),
                    std::cmp::Reverse(item.anchors.len()),
                )
            });
            let mut passages = from_recording.into_iter();
            if let Some(primary) = passages.next() {
                evidence.push(primary);
                alternates.extend(passages.take(2));
            }
        }
        for alternate in alternates {
            merge_excerpt(&mut evidence, alternate);
        }
        Ok(evidence)
    }
}

#[derive(Default)]
struct IndexedRecording {
    quality: Option<MatchQuality>,
    lookups: Vec<usize>,
}

fn merge_excerpt(out: &mut Vec<Evidence>, candidate: Evidence) {
    if let Some(existing) = out.iter_mut().find(|item| {
        item.asset_id == candidate.asset_id && item.passage.text == candidate.passage.text
    }) {
        for term in candidate.anchors {
            if !existing.anchors.contains(&term) {
                existing.anchors.push(term);
            }
        }
    } else if out.len() < MAX_EXCERPTS && !candidate.passage.text.is_empty() {
        out.push(candidate);
    }
}

fn with_context(transcript: &SearchTranscript, matched: LibraryPassageWire) -> LibraryPassageWire {
    let Some(segment) = transcript.transcript.segments.iter().find(|segment| {
        super::start_millis(segment, transcript.duration)
            .is_some_and(|start| start <= matched.start_millis)
            && super::time_millis(segment.end, None).is_some_and(|end| matched.start_millis < end)
    }) else {
        return matched;
    };
    let Some((from, _)) = source_span(&segment.text, &matched.text) else {
        return matched;
    };
    if segment.text.chars().count() <= 420 {
        let start =
            super::start_millis(segment, transcript.duration).unwrap_or(matched.start_millis);
        return transcript.passage(start, super::excerpt(&segment.text));
    }
    // Very long ASR segments still need some words on each side of the hit.
    let left = segment.text[..from]
        .char_indices()
        .rev()
        .nth(140)
        .map_or(0, |(at, _)| at);
    let text = segment.text[left..].chars().take(420).collect::<String>();
    transcript.passage(matched.start_millis, super::excerpt(&text))
}

fn model_context(evidence: &[Evidence]) -> Vec<SearchAssistantExcerpt> {
    let mut recordings = BTreeMap::new();
    evidence
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let next = u32::try_from(recordings.len() + 1).unwrap_or_default();
            SearchAssistantExcerpt {
                excerpt: u32::try_from(index + 1).unwrap_or_default(),
                recording: *recordings.entry(item.asset_id.as_str()).or_insert(next),
                text: item.passage.text.chars().take(420).collect(),
                anchors: item.anchors.clone(),
            }
        })
        .collect()
}

fn new_terms(terms: Vec<String>, query: &str, tried: &[String]) -> Vec<String> {
    let mut seen = tried
        .iter()
        .map(|term| term.to_lowercase())
        .collect::<BTreeSet<_>>();
    seen.insert(query.to_lowercase());
    terms
        .iter()
        .flat_map(|term| term.split([',', '，', '、', ';', '；', '/']))
        .map(|term| term.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|term| {
            let key = term.to_lowercase();
            ![
                "会",
                "会议",
                "录音",
                "找",
                "meeting",
                "recording",
                "discussion",
                "conversation",
            ]
            .contains(&key.as_str())
                && !SearchQuery::new(term).is_empty()
                && seen.insert(key)
        })
        .take(6)
        .collect()
}

fn activity_terms(expanded: &[String], evidence: &[Evidence], query: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    evidence
        .iter()
        .flat_map(|item| &item.anchors)
        .chain(expanded)
        .filter(|term| term.as_str() != query && seen.insert(term.to_lowercase()))
        .take(6)
        .cloned()
        .collect()
}

struct Verification<'a, 'catalog> {
    evidence: &'a [Evidence],
    corpus: &'a Corpus<'catalog>,
    clues: &'a MeetingTerms,
    names: &'a BTreeSet<String>,
    query: &'a str,
    hits: Vec<LibraryAssistHitWire>,
}

impl<'a, 'catalog> Verification<'a, 'catalog> {
    fn new(
        evidence: &'a [Evidence],
        corpus: &'a Corpus<'catalog>,
        clues: &'a MeetingTerms,
        names: &'a BTreeSet<String>,
        query: &'a str,
    ) -> Self {
        Self {
            evidence,
            corpus,
            clues,
            names,
            query,
            hits: Vec::new(),
        }
    }

    fn accept_model_match(&mut self, decision: &echo_core::SearchAssistantMatch) {
        let Some(item) = usize::try_from(decision.excerpt)
            .ok()
            .and_then(|index| index.checked_sub(1))
            .and_then(|index| self.evidence.get(index))
        else {
            return;
        };
        let quote = if decision.quote.is_empty() {
            self.supporting_clause(item)
        } else {
            source_quote(&item.passage.text, &decision.quote)
        };
        if let Some(quote) = quote {
            self.accept(item, quote);
        }
    }

    fn accept_supported_passages(&mut self) {
        for item in self.evidence {
            if let Some(quote) = self.supporting_clause(item) {
                self.accept(item, quote);
            }
        }
    }

    fn supporting_clause<'text>(&self, item: &'text Evidence) -> Option<&'text str> {
        let direct = item
            .anchors
            .iter()
            .any(|anchor| anchor == self.query)
            .then(|| SearchQuery::new(self.query));
        best_clause(&item.passage.text, |text| {
            self.clues.can_confirm_from_source() && self.clues.supports(text)
                || direct
                    .as_ref()
                    .is_some_and(|query| query.all_terms_in_passage(text))
        })
    }

    fn accept(&mut self, item: &Evidence, quote: &str) {
        if self.hits.iter().any(|hit| hit.asset_id == item.asset_id) {
            return;
        }
        let Some(transcript) = self
            .corpus
            .transcripts
            .get(&item.asset_id)
            .and_then(Option::as_ref)
        else {
            return;
        };
        // Recover punctuation from the original ASR when the candidate came from alignment.
        let Some(original) = source_quote(&transcript.transcript.text, quote) else {
            return;
        };
        let full_text = transcript.transcript.text.to_lowercase();
        if !self.clues.supports(original)
            || self
                .names
                .iter()
                .any(|name| !full_text.contains(&name.to_lowercase()))
            || !item
                .anchors
                .iter()
                .any(|anchor| SearchQuery::new(anchor).passage_score(original) > 0)
        {
            return;
        }
        let near = item.passage.start_millis;
        let aligned = transcript.alignment.as_ref().and_then(|alignment| {
            aligned_passages::quote_start(
                &transcript.transcript.text,
                &alignment.text,
                &alignment.items,
                original,
                near,
                transcript.duration,
            )
        });
        let start_millis = aligned.unwrap_or_else(|| {
            transcript
                .transcript
                .segments
                .iter()
                .filter_map(|segment| {
                    source_quote(&segment.text, original)?;
                    super::start_millis(segment, transcript.duration)
                })
                .min_by_key(|start| start.abs_diff(near))
                .unwrap_or(near)
        });
        self.hits.push(LibraryAssistHitWire {
            asset_id: item.asset_id.clone(),
            text: original.to_owned(),
            start_millis,
            original_path: item.passage.original_path.clone(),
        });
    }
}

fn best_clause(text: &str, supports: impl Fn(&str) -> bool) -> Option<&str> {
    let mut starts = vec![0];
    starts.extend(
        text.match_indices(['。', '！', '？', '，', '.', '!', '?', '；', ';'])
            .map(|(index, punctuation)| index + punctuation.len()),
    );
    if starts.last().copied() != Some(text.len()) {
        starts.push(text.len());
    }
    starts
        .iter()
        .enumerate()
        .flat_map(|(index, &start)| {
            starts[index + 1..]
                .iter()
                .take(3)
                .map(move |&end| text[start..end].trim())
        })
        .filter(|candidate| {
            !candidate.is_empty() && candidate.chars().count() <= 240 && supports(candidate)
        })
        .min_by_key(|candidate| candidate.chars().count())
}

fn source_quote<'a>(source: &'a str, proposal: &str) -> Option<&'a str> {
    let (from, through) = source_span(source, proposal)?;
    source.get(from..through)
}

fn source_span(source: &str, proposal: &str) -> Option<(usize, usize)> {
    let key = proposal
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect::<String>();
    if key.chars().count() < 4 {
        return None;
    }
    let mut normalized = String::new();
    let mut boundaries = Vec::new();
    for (start, c) in source.char_indices().filter(|(_, c)| c.is_alphanumeric()) {
        for lowered in c.to_lowercase() {
            boundaries.push((normalized.len(), start, start + c.len_utf8()));
            normalized.push(lowered);
        }
    }
    let start = normalized.find(&key)?;
    let end = start + key.len();
    let (_, from, _) = *boundaries.iter().find(|(offset, _, _)| *offset == start)?;
    let (_, _, through) = *boundaries
        .iter()
        .rev()
        .find(|(offset, _, _)| *offset < end)?;
    Some((from, through))
}

#[cfg(test)]
mod tests;
