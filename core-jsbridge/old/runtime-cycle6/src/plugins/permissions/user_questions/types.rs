//! Client-safe question, answer, and view types
//! (packages/interaction/user-questions/src/types.ts). Optional fields are
//! omitted from the wire shape, never `null`.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One selectable answer offered to the user.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskUserQuestionOption {
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// A localized text: `en` plus any other locales.
pub type LocalizedText = BTreeMap<String, String>;

/// The approval card's display texts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalDisplay {
    pub question: LocalizedText,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<LocalizedText>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approve: Option<LocalizedText>,
}

/// The approval's subject, for human recognition only.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalSubject {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

/// A caller-declared presentation intent (`AskUserQuestionIntent`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum AskUserQuestionIntent {
    /// A plan submitted for review; `approve` names the approving option.
    #[serde(rename = "plan-review")]
    PlanReview {
        approve: String,
        #[serde(rename = "callId", default, skip_serializing_if = "Option::is_none")]
        call_id: Option<String>,
    },
    /// A blocking permission decision with fixed actions.
    #[serde(rename = "approval")]
    Approval {
        approve: String,
        reject: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        always: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subject: Option<ApprovalSubject>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        display: Option<ApprovalDisplay>,
    },
}

/// One question in a request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AskUserQuestionItem {
    pub id: String,
    pub question: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<AskUserQuestionOption>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multi_select: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<AskUserQuestionIntent>,
}

impl AskUserQuestionItem {
    /// A bare question.
    pub fn new(id: impl Into<String>, question: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            question: question.into(),
            detail: None,
            header: None,
            options: None,
            multi_select: None,
            intent: None,
        }
    }
}

/// The answer to one question.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskUserQuestionAnswerItem {
    pub id: String,
    pub selected: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom: Option<String>,
}

/// The human's answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskUserQuestionAnswer {
    pub answers: Vec<AskUserQuestionAnswerItem>,
}

/// `open` while the tool call may still return the answer; `continued`
/// once the answer can only arrive as a new turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UserQuestionState {
    Open,
    Continued,
}

/// One unanswered timed call.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PendingUserQuestion {
    pub call_id: String,
    pub questions: Vec<AskUserQuestionItem>,
    pub state: UserQuestionState,
}

/// One settled timed call and the answers it settled with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SettledUserQuestion {
    pub call_id: String,
    pub answers: Vec<AskUserQuestionAnswerItem>,
}

/// Both halves of one Session's timed question state.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserQuestionProjectionView {
    pub active: Vec<PendingUserQuestion>,
    pub settled: Vec<SettledUserQuestion>,
}
