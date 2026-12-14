//! Per-guest main document state and the network failures that can describe it.
use serde::Deserialize;
use std::collections::VecDeque;

#[path = "chromium_net_errors.rs"]
mod codes;
pub(crate) fn net_error(name: &str) -> Option<Failure> {
    codes::lookup(name)
}
pub(super) const IGNORED: i32 = codes::IGNORED;

pub(crate) type Failure = (i32, &'static str);

#[derive(Default)]
pub(super) struct DocumentLoad {
    pub id: u64,
    pub loading: bool,
    document_visible: bool,
    pub content: Option<bool>,
    pub new_source: bool,
}

impl DocumentLoad {
    pub fn start(&mut self, id: u64, redirected: bool) -> bool {
        if redirected && self.id != 0 && (id != self.id || !self.loading) {
            return false;
        }
        if id != self.id || !self.loading {
            self.content = None;
            self.new_source = false;
        }
        self.id = id;
        self.loading = true;
        true
    }

    // SourceChanged precedes ContentLoading and cannot identify an error page.
    // Only a committed, ordinary document can supply a persistent tab title.
    pub fn content(&mut self, id: u64, error_page: bool) -> bool {
        if self.id != id || !self.loading || self.content == Some(!error_page) {
            return false;
        }
        self.content = Some(!error_page);
        self.document_visible = !error_page;
        self.document_visible
    }

    pub fn can_show_document(&self) -> bool {
        self.document_visible && (!self.loading || self.content == Some(true))
    }

    pub fn finish(&mut self, id: u64, success: bool) -> Option<bool> {
        if self.id != id || !self.loading {
            return None;
        }
        // A restored document may finish without a fresh ContentLoading event.
        let commit = success && self.new_source && self.content.is_none();
        if commit {
            self.document_visible = true;
        }
        self.loading = false;
        Some(commit)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NetworkEvent<'a> {
    #[serde(rename = "type")]
    resource: &'a str,
    request_id: &'a str,
    error_text: &'a str,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FrameResult<'a> {
    #[serde(borrow)]
    frame_tree: FrameTree<'a>,
}
#[derive(Deserialize)]
struct FrameTree<'a> {
    #[serde(borrow)]
    frame: Frame<'a>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Frame<'a> {
    loader_id: &'a str,
    parent_id: Option<&'a str>,
    unreachable_url: Option<String>,
}

#[derive(Default)]
pub(crate) struct DocumentFailures {
    recent: VecDeque<(String, Failure)>,
    awaiting: Option<(String, u64)>,
}

impl DocumentFailures {
    pub fn supersede(&mut self) {
        self.awaiting = None;
    }

    pub fn record(&mut self, json: &str) -> Option<(u64, Failure)> {
        let event = serde_json::from_str::<NetworkEvent<'_>>(json).ok()?;
        if event.resource != "Document"
            || event.request_id.is_empty()
            || event.request_id.len() > 128
        {
            return None;
        }
        let error = event.error_text.strip_prefix("net::").and_then(net_error)?;
        if self
            .awaiting
            .as_ref()
            .is_some_and(|(token, _)| token == event.request_id)
        {
            return self.awaiting.take().map(|(_, id)| (id, error));
        }
        // A failed iframe can report the same URL as the top frame. Keep only
        // document tokens and codes and resolve the *root* loader after completion.
        if self.recent.len() == 64 {
            self.recent.pop_front();
        }
        self.recent.push_back((event.request_id.to_owned(), error));
        None
    }

    pub fn take_root(&mut self, json: &str, error_page: bool, id: u64) -> Option<Failure> {
        let frame = serde_json::from_str::<FrameResult<'_>>(json)
            .ok()?
            .frame_tree
            .frame;
        let unreachable = !frame.unreachable_url.as_deref().unwrap_or("").is_empty();
        if frame.parent_id.is_some() || unreachable != error_page {
            return None;
        }
        if frame.loader_id.is_empty() || frame.loader_id.len() > 128 {
            return None;
        }
        self.awaiting = None;
        if let Some(index) = self
            .recent
            .iter()
            .rposition(|(token, _)| token == frame.loader_id)
        {
            self.recent.remove(index).map(|(_, error)| error)
        } else {
            self.awaiting = Some((frame.loader_id.to_owned(), id));
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_committed_top_documents_supply_the_persisted_title() {
        let mut load = DocumentLoad::default();
        assert!(load.start(1, false));
        load.new_source = true;
        assert!(load.content(1, false));
        assert!(!load.content(1, false));
        assert_eq!(load.finish(1, true), Some(false));
        assert!(load.start(2, false));
        assert!(!load.can_show_document());
        assert!(load.start(3, false));
        assert!(!load.start(2, true));
        assert!(load.start(3, true));
        assert!(!load.content(2, false));
        assert_eq!(load.finish(2, false), None);
        assert!(!load.content(3, true));
        assert_eq!(load.finish(3, false), Some(false));
        assert!(!load.can_show_document());
        assert!(load.start(4, false));
        load.new_source = true;
        assert_eq!(load.finish(4, true), Some(true));
        assert!(load.can_show_document());
    }

    #[test]
    fn matches_only_the_failed_root_loader_and_uses_the_electron_error_catalog() {
        let event = |id: &str, kind: &str, name: &str| {
            serde_json::json!({
                "requestId":id, "type":kind, "errorText":format!("net::{name}")
            })
            .to_string()
        };
        let tree = |id: &str, unreachable: &str| {
            serde_json::json!({"frameTree":{
                "frame":{"loaderId":id,"unreachableUrl":unreachable},
                "childFrames":[{"frame":{"loaderId":"sub","unreachableUrl":unreachable}}]
            }})
            .to_string()
        };
        let mut failures = DocumentFailures::default();
        failures.record(&event("sub", "Document", "ERR_CONNECTION_REFUSED"));
        failures.record(&event("asset", "Image", "ERR_CONNECTION_RESET"));
        failures.record(&event("main", "Document", "ERR_NAME_NOT_RESOLVED"));
        assert_eq!(failures.take_root(&tree("main", ""), true, 7), None);
        assert_eq!(
            failures.take_root(&tree("asset", "https://invalid.test"), true, 7),
            None
        );
        assert_eq!(
            failures.take_root(&tree("next", "https://invalid.test"), true, 7),
            None
        );
        assert_eq!(
            failures.take_root(&tree("main", "https://invalid.test"), true, 7),
            Some((-105, "ERR_NAME_NOT_RESOLVED"))
        );
        assert_eq!(
            failures.take_root(&tree("main", "https://invalid.test"), true, 7),
            None
        );
        failures.record(&event("partial", "Document", "ERR_CONTENT_LENGTH_MISMATCH"));
        assert_eq!(
            failures.take_root(&tree("partial", ""), false, 8),
            Some((-354, "ERR_CONTENT_LENGTH_MISMATCH"))
        );
        assert_eq!(
            failures.take_root(&tree("late", "https://invalid.test"), true, 9),
            None
        );
        assert_eq!(
            failures.record(&event("late", "Document", "ERR_CONNECTION_REFUSED")),
            Some((9, (-102, "ERR_CONNECTION_REFUSED")))
        );
        assert_eq!(
            failures.take_root(&tree("old", "https://invalid.test"), true, 10),
            None
        );
        failures.supersede();
        assert_eq!(
            failures.record(&event("old", "Document", "ERR_CONNECTION_REFUSED")),
            None
        );
        assert_eq!(net_error("ERR_ABORTED").unwrap().0, IGNORED);
        assert!(net_error("ERR_FUTURE_VALUE").is_none());
    }
}
