//! The single scope and tool contract used by the native and external Codex clients.
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::library_lookup::{
    assistant::new_library_assist, library_search_passages, library_text_matches,
};

pub(super) const INSTRUCTIONS: &str = "You work with the active Echo audio library window. Use echo_library_context and echo_search_library to find recordings, and try alternative distinctive words when needed. Echo shows the original quotes and audition controls locally. You receive opaque handles and status only. Never infer the content of a recording or invent quotes or timestamps. You can prepare a listening sequence or a new collection from handles. Echo presents a local review before it opens or saves anything. Refer the user to the results and review in Echo. Use only the Echo tools and give a brief plain-text reply in the user's language.";

const MAX_RESULTS: usize = 6;
const MAX_VISIBLE_RESULTS: usize = 12;
const MAX_REMEMBERED: usize = 32;
const MAX_PROPOSAL: usize = 12;

pub(super) fn definitions() -> Vec<Value> {
    let handles = || json!({"type":"array","items":{"type":"string"},"minItems":1,"maxItems":MAX_PROPOSAL,"uniqueItems":true});
    let definition = |name: &str, description: &str, properties: Value, required: &[&str]| {
        json!({"name":name,"description":description,"inputSchema":{
            "type":"object","properties":properties,"required":required,"additionalProperties":false
        }})
    };
    vec![
        definition(
            "echo_library_context",
            "Check whether the active Echo library and its current selection are available. The selection is an anonymous handle.",
            json!({}),
            &[],
        ),
        definition(
            "echo_search_library",
            "Find recordings in the active Echo collection and filters. Use a short search phrase. Echo displays the matching passages locally.",
            json!({"query":{"type":"string","minLength":1,"maxLength":240}}),
            &["query"],
        ),
        definition(
            "echo_prepare_listening",
            "Stage a sequence of earlier search or selection handles in the given order. The user reviews and opens Listening Mode in Echo.",
            json!({"handles":handles()}),
            &["handles"],
        ),
        definition(
            "echo_prepare_collection",
            "Stage a new Echo collection. The user reviews its name and members in Echo before creating it.",
            json!({"name":{"type":"string","minLength":1,"maxLength":80},"handles":handles()}),
            &["name", "handles"],
        ),
        definition(
            "echo_review_status",
            "Check the native status of the most recent proposal. Only applied confirms that the user accepted.",
            json!({}),
            &[],
        ),
    ]
}

pub(super) fn known_tool(name: &str) -> bool {
    matches!(
        name,
        "echo_library_context"
            | "echo_search_library"
            | "echo_prepare_listening"
            | "echo_prepare_collection"
            | "echo_review_status"
    )
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Scope {
    pub(crate) ids: Vec<String>,
    pub(crate) revision: i32,
    pub(crate) endpoint: String,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct Hit {
    handle: String,
    asset_id: String,
    text: String,
    start_millis: u64,
    original_path: String,
    query: String,
}

impl Hit {
    fn same_passage(&self, other: &Self) -> bool {
        self.asset_id == other.asset_id
            && self.start_millis == other.start_millis
            && self.original_path == other.original_path
            && self.text == other.text
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Proposal {
    id: String,
    kind: &'static str,
    name: String,
    matches: Vec<Hit>,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct Projection {
    version: u64,
    searching: bool,
    query: String,
    status: &'static str,
    matches: Vec<Hit>,
    proposal: Option<Proposal>,
    review_status: &'static str,
}

#[derive(Debug, Default)]
struct State {
    context: Scope,
    generation: u64,
    selected: Option<Hit>,
    searching: bool,
    known: BTreeMap<String, Hit>,
    order: VecDeque<String>,
    active_review: Option<String>,
    projection: Projection,
}

impl State {
    fn select(&mut self, selected: &str) {
        if self
            .selected
            .as_ref()
            .is_some_and(|item| item.asset_id == selected)
        {
            return;
        }
        self.selected = self
            .context
            .ids
            .binary_search_by(|id| id.as_str().cmp(selected))
            .is_ok()
            .then(|| Hit {
                handle: new_handle(),
                asset_id: selected.to_owned(),
                ..Hit::default()
            });
    }

    fn remember(&mut self, query: &str, hits: &mut [Hit]) {
        if hits.is_empty() {
            return;
        }
        for hit in &mut *hits {
            if let Some(earlier) = self
                .known
                .values()
                .find(|previous| previous.same_passage(hit))
            {
                hit.handle.clone_from(&earlier.handle);
                self.order.retain(|handle| handle != &hit.handle);
            }
            hit.query = query.to_owned();
            self.order.push_back(hit.handle.clone());
            self.known.insert(hit.handle.clone(), hit.clone());
        }
        while self.order.len() > MAX_REMEMBERED {
            if let Some(id) = self.order.pop_front() {
                self.known.remove(&id);
            }
        }
        let earlier = std::mem::take(&mut self.projection.matches);
        self.projection.matches = hits
            .iter()
            .cloned()
            .chain(
                earlier
                    .into_iter()
                    .filter(|old| !hits.iter().any(|hit| hit.handle == old.handle)),
            )
            .take(MAX_VISIBLE_RESULTS)
            .collect();
    }
}

#[derive(Debug)]
pub(super) struct LibraryTools {
    catalog: String,
    state: Mutex<State>,
}

impl LibraryTools {
    pub(super) fn new(catalog: String) -> Self {
        Self {
            catalog,
            state: Mutex::new(State::default()),
        }
    }

    pub(super) fn publish(&self, scope: Scope, selected: &str) {
        let mut state = self.state.lock().expect("Echo Codex state");
        if scope != state.context {
            state.context = scope;
            state.generation += 1;
            state.known.clear();
            state.order.clear();
            state.selected = None;
            state.projection.matches.clear();
            state.projection.query.clear();
            state.projection.status = "";
            if state.projection.proposal.take().is_some() {
                state.projection.review_status = "scope_changed";
            }
            state.projection.version += 1;
        }
        state.select(selected);
    }

    pub(super) fn select(&self, selected: &str) {
        self.state
            .lock()
            .expect("Echo Codex state")
            .select(selected);
    }

    pub(super) fn projection(&self, after: Option<u64>) -> String {
        let state = self.state.lock().expect("Echo Codex state");
        if after == Some(state.projection.version) {
            return String::new();
        }
        serde_json::to_string(&state.projection).expect("serializable Echo view")
    }

    pub(super) fn call(
        &self,
        tool: &str,
        args: Value,
        cancelled: &AtomicBool,
    ) -> Result<Value, &'static str> {
        if cancelled.load(Ordering::Acquire) {
            return Err("stopped");
        }
        match tool {
            "echo_search_library" => {
                let args: Search = serde_json::from_value(args).map_err(|_| "invalid_arguments")?;
                self.search(&args.query, cancelled)
            }
            "echo_prepare_collection" => {
                let args: Collection =
                    serde_json::from_value(args).map_err(|_| "invalid_arguments")?;
                let name = args.name.trim();
                if name.is_empty() || name.chars().count() > 80 || name.contains(char::is_control) {
                    return Err("invalid_collection_name");
                }
                self.propose("collection", name, &args.handles)
            }
            "echo_prepare_listening" => {
                let args: Listening =
                    serde_json::from_value(args).map_err(|_| "invalid_arguments")?;
                self.propose("listening", "", &args.handles)
            }
            "echo_library_context" if empty_object(&args) => {
                let state = self.state.lock().expect("Echo Codex state");
                Ok(json!({"ready": !state.context.ids.is_empty(),
                    "selection": state.selected.as_ref().map(|hit| &hit.handle)}))
            }
            "echo_review_status" if empty_object(&args) => {
                let state = self.state.lock().expect("Echo Codex state");
                Ok(json!({"status": state.projection.review_status}))
            }
            _ => Err("unknown_tool_or_arguments"),
        }
    }

    fn search(&self, query: &str, cancelled: &AtomicBool) -> Result<Value, &'static str> {
        let query = query.trim();
        if query.is_empty() || query.chars().count() > 240 || query.contains(char::is_control) {
            return Err("invalid_query");
        }

        let (generation, scope) = {
            let mut state = self.state.lock().expect("Echo Codex state");
            if state.context.ids.is_empty() {
                return Err("empty_scope");
            }
            if state.searching {
                return Err("search_busy");
            }
            state.searching = true;
            state.projection.searching = true;
            state.projection.query = query.to_owned();
            state.projection.status = "";
            state.projection.version += 1;
            (state.generation, state.context.clone())
        };

        let result = self.find(query, &scope, cancelled);
        let mut state = self.state.lock().expect("Echo Codex state");
        state.searching = false;
        state.projection.searching = false;
        state.projection.version += 1;
        if state.generation != generation || cancelled.load(Ordering::Acquire) {
            return Err("scope_changed_or_stopped");
        }
        let (mut hits, review_unavailable) = match result {
            Ok(found) => found,
            Err(problem) => {
                state.projection.status = "unavailable";
                return Err(problem);
            }
        };
        state.remember(query, &mut hits);
        let status = if !hits.is_empty() {
            "found"
        } else if review_unavailable {
            "unavailable"
        } else {
            "no_evidence"
        };
        let receipt = json!({"status":status, "matches": hits.iter().map(|hit| json!({
            "handle":hit.handle, "has_audition":!hit.original_path.is_empty()
        })).collect::<Vec<_>>()});
        state.projection.status = status;
        Ok(receipt)
    }

    fn find(
        &self,
        query: &str,
        scope: &Scope,
        cancelled: &AtomicBool,
    ) -> Result<(Vec<Hit>, bool), &'static str> {
        let initial = library_text_matches(&self.catalog, query, &[], &scope.ids)
            .map_err(|_| "search_unavailable")?;
        let strong = initial
            .iter()
            .any(|hit| hit.evidence == "transcript" && hit.quality == 3);
        let mut hits = Vec::new();
        let mut review_unavailable = false;

        if !strong && !cancelled.load(Ordering::Acquire) {
            let review = new_library_assist();
            review.run(&self.catalog, &scope.endpoint, query, &scope.ids, &[]);
            let reviewed = review.snapshot();
            review_unavailable = reviewed.status == "unavailable";
            for hit in reviewed.hits.into_iter().take(MAX_RESULTS) {
                hits.push(Hit {
                    handle: new_handle(),
                    asset_id: hit.asset_id,
                    text: hit.text,
                    start_millis: hit.start_millis,
                    original_path: hit.original_path,
                    query: String::new(),
                });
            }
        }
        for hit in initial.into_iter().filter(|hit| hit.quality >= 2) {
            if hits.len() == MAX_RESULTS || cancelled.load(Ordering::Acquire) {
                break;
            }
            if hits.iter().any(|saved| saved.asset_id == hit.asset_id) {
                continue;
            }
            let passage = if hit.evidence == "transcript" {
                library_search_passages(&self.catalog, &hit.asset_id, query)
                    .ok()
                    .and_then(|passages| passages.into_iter().next())
            } else {
                None
            };
            hits.push(Hit {
                handle: new_handle(),
                asset_id: hit.asset_id,
                text: passage
                    .as_ref()
                    .map_or(hit.snippet, |found| found.text.clone()),
                start_millis: passage.as_ref().map_or(0, |found| found.start_millis),
                original_path: passage.map_or_else(String::new, |found| found.original_path),
                query: String::new(),
            });
        }
        Ok((hits, review_unavailable))
    }

    fn propose(
        &self,
        kind: &'static str,
        name: &str,
        handles: &[String],
    ) -> Result<Value, &'static str> {
        if handles.is_empty() || handles.len() > MAX_PROPOSAL {
            return Err("invalid_proposal_size");
        }
        let mut state = self.state.lock().expect("Echo Codex state");
        if state.projection.proposal.is_some() || state.active_review.is_some() {
            return Err("review_pending");
        }
        let mut unique = BTreeSet::new();
        let matches = handles
            .iter()
            .map(|id| {
                let hit = state
                    .known
                    .get(id)
                    .or_else(|| state.selected.as_ref().filter(|hit| &hit.handle == id))
                    .ok_or("unknown_or_stale_handle")?;
                if unique.insert(&hit.asset_id) {
                    Ok(hit.clone())
                } else {
                    Err("duplicate_recording")
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        let id = new_handle();
        let receipt = json!({"status":"review_required","proposal":id,"count":matches.len()});
        state.projection.proposal = Some(Proposal {
            id,
            kind,
            name: name.to_owned(),
            matches,
        });
        state.projection.review_status = "review_required";
        state.projection.version += 1;
        Ok(receipt)
    }

    pub(super) fn take_proposal(&self, id: &str, approve: bool) -> String {
        let mut state = self.state.lock().expect("Echo Codex state");
        if !state
            .projection
            .proposal
            .as_ref()
            .is_some_and(|proposal| proposal.id == id)
        {
            return String::new();
        }
        let proposal = state
            .projection
            .proposal
            .take()
            .expect("matches proposal id");
        state.projection.version += 1;
        if approve {
            state.active_review = Some(proposal.id.clone());
            state.projection.review_status = "applying";
            serde_json::to_string(&proposal).expect("serializable Echo proposal")
        } else {
            state.projection.review_status = "dismissed";
            String::new()
        }
    }

    pub(super) fn report(&self, id: &str, success: bool) {
        let mut state = self.state.lock().expect("Echo Codex state");
        if state.active_review.as_deref() == Some(id) {
            state.active_review = None;
            state.projection.review_status = if success { "applied" } else { "failed" };
            state.projection.version += 1;
        }
    }
}

fn empty_object(value: &Value) -> bool {
    value.as_object().is_some_and(serde_json::Map::is_empty)
}

fn new_handle() -> String {
    Uuid::new_v4().simple().to_string()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Search {
    query: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Collection {
    name: String,
    handles: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Listening {
    handles: Vec<String>,
}

#[cfg(test)]
mod tests;
