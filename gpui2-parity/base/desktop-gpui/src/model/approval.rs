//! Pending tool approvals (toolkit-free): the original client's
//! `approval/request` answerer (packages/client/ui-approval: index.ts,
//! ApprovalPanel.tsx, ApprovalCard.tsx and its `en` dictionary).
//!
//! The Host asks through the `approval/request` waterfall; the shell's
//! answerer (host.rs) hands each request to the window as a [`Request`] and
//! waits for the card's answer. One request per Session takes the
//! composer's place (`conversation.composer` takeover), oldest first; an
//! answer locks the card until it settles (a failed answer unlocks it); a
//! withdrawn request (its signal aborted) leaves without an answer.
use std::collections::VecDeque;

/// The card's copy (`approval` namespace, `en`).
pub mod copy {
    pub const WAITING: &str = "Waiting for approval";
    pub const DETAIL: &str = "Approval details";
    pub const REJECT: &str = "Reject";
    pub const ALLOW_ONCE: &str = "Allow once";
    /// `escalation`, with `{toolName}`.
    pub fn escalation(tool: &str) -> String {
        format!("Tool {tool} requests privileged execution")
    }
}

/// One request as the window sees it (`PendingApproval`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    /// The shell's own key for the request (`requestKey`).
    pub key: u64,
    pub session_id: String,
    pub tool_name: String,
    pub call_id: Option<String>,
    /// The audit reason (kept intact).
    pub reason: Option<String>,
    /// Localized presentation, `en` first.
    pub display_reason: Option<Vec<(String, String)>>,
}

/// The two answers the card gives (`ApprovalOutcome`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    AllowedOnce,
    Rejected,
}

/// `locale.resolveText`: the active locale's text, else its fallbacks, else `en`.
pub fn resolve_text(text: &[(String, String)], chain: &[&str]) -> Option<String> {
    let lookup = |locale: &str| text.iter().find(|(key, _)| key.eq_ignore_ascii_case(locale)).map(|(_, text)| text.clone());
    chain.iter().find_map(|locale| lookup(locale)).or_else(|| lookup("en"))
}

impl Request {
    /// The card's headline (ApprovalPanel): the display reason in the UI
    /// language, else the reason, else the escalation sentence.
    pub fn title(&self, chain: &[&str]) -> String {
        self.display_reason
            .as_deref()
            .and_then(|text| resolve_text(text, chain))
            .or_else(|| self.reason.clone())
            .unwrap_or_else(|| copy::escalation(&self.tool_name))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    pub request: Request,
    /// An answer is in flight: actions are locked (`aria-busy`).
    pub answered: bool,
}

/// The window's pending requests, in arrival order.
#[derive(Clone, Debug, Default)]
pub struct Desk {
    pending: VecDeque<Pending>,
}

impl Desk {
    pub fn push(&mut self, request: Request) {
        self.pending.push_back(Pending { request, answered: false });
    }

    /// The request a Session's composer shows: its oldest.
    pub fn current(&self, session_id: &str) -> Option<&Pending> {
        self.pending.iter().find(|pending| pending.request.session_id == session_id)
    }

    /// Whether a Session waits for an approval.
    pub fn waiting(&self, session_id: &str) -> bool {
        self.current(session_id).is_some()
    }

    /// Lock the request for an answer: `false` when it is gone or already
    /// answered (a second click, a repeat key).
    pub fn answer(&mut self, key: u64) -> bool {
        match self.pending.iter_mut().find(|pending| pending.request.key == key) {
            Some(pending) if !pending.answered => {
                pending.answered = true;
                true
            }
            _ => false,
        }
    }

    /// The answer reached the Host: the request leaves.
    pub fn settled(&mut self, key: u64) {
        self.pending.retain(|pending| pending.request.key != key);
    }

    /// The answer could not be delivered: the card unlocks.
    pub fn failed(&mut self, key: u64) {
        if let Some(pending) = self.pending.iter_mut().find(|pending| pending.request.key == key) {
            pending.answered = false;
        }
    }

    /// The Host withdrew the request (cancelled turn): it leaves unanswered.
    pub fn withdraw(&mut self, key: u64) {
        self.settled(key);
    }

    /// Every request of a removed Session leaves.
    pub fn forget_session(&mut self, session_id: &str) -> Vec<u64> {
        let keys = self.pending.iter().filter(|pending| pending.request.session_id == session_id).map(|pending| pending.request.key).collect();
        self.pending.retain(|pending| pending.request.session_id != session_id);
        keys
    }

    pub fn len(&self) -> usize {
        self.pending.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
}

/// A key press on the focused card (ApprovalFlow `keydown`): Enter allows
/// once, Escape rejects; modified keys, repeats and keys that belong to an
/// IME composition answer nothing.
pub fn key_answer(key: &str, modified: bool, repeat: bool, composing: bool) -> Option<Answer> {
    if modified || repeat || composing {
        return None;
    }
    match key {
        "enter" => Some(Answer::AllowedOnce),
        "escape" => Some(Answer::Rejected),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(key: u64, session: &str) -> Request {
        Request { key, session_id: session.into(), tool_name: "bash".into(), call_id: None, reason: None, display_reason: None }
    }

    // ui-approval/tests/ui-approval.client.spec.tsx (copy through the real `en` dictionary).
    #[test]
    fn titles() {
        assert_eq!(request(1, "s1").title(&["en"]), "Tool bash requests privileged execution");
        let reasoned = Request { reason: Some("Run this exact command".into()), call_id: Some("call-1".into()), ..request(1, "s1") };
        assert_eq!(reasoned.title(&["en"]), "Run this exact command");
        let localized = Request {
            reason: Some("audit reason".into()),
            display_reason: Some(vec![("en".into(), "English explanation".into()), ("zh".into(), "中文说明".into())]),
            ..request(1, "s1")
        };
        assert_eq!(localized.title(&["en"]), "English explanation");
        assert_eq!(localized.title(&["zh"]), "中文说明");
        // An unknown UI language falls back to English; the audit reason stays intact.
        assert_eq!(localized.title(&["ko"]), "English explanation");
        assert_eq!(localized.reason.as_deref(), Some("audit reason"));
    }

    #[test]
    fn one_card_per_session_locked_while_answering() {
        let mut desk = Desk::default();
        desk.push(request(1, "s1"));
        desk.push(request(2, "s2"));
        desk.push(request(3, "s1"));
        assert_eq!(desk.current("s1").unwrap().request.key, 1);
        assert_eq!(desk.current("s2").unwrap().request.key, 2);
        assert!(desk.answer(1));
        assert!(desk.current("s1").unwrap().answered);
        // Locked: a second answer is refused synchronously.
        assert!(!desk.answer(1));
        // A failed answer re-enables the card.
        desk.failed(1);
        assert!(desk.answer(1));
        desk.settled(1);
        assert_eq!(desk.current("s1").unwrap().request.key, 3);
        desk.withdraw(3);
        assert!(!desk.waiting("s1"));
        assert!(!desk.answer(3));
        assert_eq!(desk.forget_session("s2"), vec![2]);
        assert!(desk.is_empty());
    }

    #[test]
    fn keys() {
        assert_eq!(key_answer("enter", false, false, false), Some(Answer::AllowedOnce));
        assert_eq!(key_answer("escape", false, false, false), Some(Answer::Rejected));
        assert_eq!(key_answer("enter", true, false, false), None);
        assert_eq!(key_answer("enter", false, true, false), None);
        assert_eq!(key_answer("enter", false, false, true), None);
        assert_eq!(key_answer("a", false, false, false), None);
    }
}
