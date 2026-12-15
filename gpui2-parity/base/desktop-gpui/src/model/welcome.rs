//! The first-run welcome flow (original apps/desktop/src/client/WelcomePage.tsx,
//! welcome-api.ts `needsWelcome`). Toolkit-free: pages, the API-key rules,
//! the sign-in attempt display, and the visible copy in DOM order (the
//! original's `tests/expected/welcome/*.expected.txt` are the test oracle).
//!
//! The app shows the welcome window instead of the workspace when neither a
//! signed-in account nor an API key is stored (`WelcomeState::needs_welcome`
//! from `ported_runtime::desktop_welcome`). Saving a key or "Set up later"
//! enters the workspace; neither writes an onboarding-completion setting.
use ported_runtime::desktop_locale::DesktopMessages;

/// The three pages of the welcome window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Entry,
    Key,
    Account,
}

/// A sign-in attempt as the account service reports it (`AccountView.attempt`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attempt {
    pub id: String,
    /// `starting`, `waiting-browser`, `exchanging`, `committing`,
    /// `succeeded`, `expired`, `failed`, `cancelled`.
    pub phase: String,
}

impl Attempt {
    /// `AccountView.attempt` (JSON) → attempt; `null` or malformed → none.
    pub fn from_view(view: &serde_json::Value) -> Option<Self> {
        let attempt = &view["attempt"];
        Some(Self { id: attempt["id"].as_str()?.to_owned(), phase: attempt["phase"].as_str()?.to_owned() })
    }
}

/// Copy-link feedback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CopyStatus {
    #[default]
    Idle,
    Busy,
    Copied,
    Failed,
}

/// The form's error line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormError {
    Blank,
    Invalid,
    SaveFailed,
    ContinueFailed,
}

impl FormError {
    pub fn text(self, m: &DesktopMessages) -> &'static str {
        match self {
            FormError::Blank => m.welcomeKeyBlank,
            FormError::Invalid => m.welcomeKeyInvalid,
            FormError::SaveFailed => m.welcomeKeyFailed,
            FormError::ContinueFailed => m.welcomeContinueFailed,
        }
    }
}

/// JavaScript `String.prototype.trim` (Unicode white space and the BOM).
fn js_trim(value: &str) -> &str {
    value.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}

/// The key rules of `saveKey`: printable ASCII without spaces, not an
/// environment assignment (`NAME=value`), not wrapped in matching quotes.
pub fn validate_key(draft: &str) -> Result<String, FormError> {
    let value = js_trim(draft);
    let printable = !value.is_empty() && value.bytes().all(|b| (0x21..=0x7e).contains(&b));
    let assignment = {
        let bytes = value.as_bytes();
        bytes.first().is_some_and(u8::is_ascii_uppercase) && {
            let name = bytes.iter().skip(1).take_while(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || **b == b'_').count();
            bytes.get(1 + name) == Some(&b'=') && bytes.get(2 + name).is_some_and(|b| *b != b'=')
        }
    };
    let quoted = {
        let first = value.chars().next();
        matches!(first, Some('"' | '\'' | '`')) && value.chars().last() == first
    };
    if !printable || assignment || quoted {
        return Err(if value.is_empty() { FormError::Blank } else { FormError::Invalid });
    }
    Ok(value.to_owned())
}

/// What the view does after an action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    Nothing,
    /// Focus the key input (a rejected key).
    FocusInput,
    /// Store this key (`saveApiKey`), then call [`WelcomeFlow::saved`].
    Save(String),
    /// Enter the workspace without a key (`skip`), then [`WelcomeFlow::skipped`].
    Skip,
    /// Start a sign-in (`startSignIn`), then [`WelcomeFlow::sign_in_answered`] with this revision.
    StartSignIn(u64),
    /// Cancel this attempt, then [`WelcomeFlow::cancel_answered`] with the revision.
    Cancel { id: String, revision: u64 },
    /// Copy this attempt's link, then [`WelcomeFlow::copy_answered`].
    CopyLink(String),
}

#[derive(Debug, Default, Clone)]
pub struct WelcomeFlow {
    pub page: Page,
    pub attempt: Option<Attempt>,
    pub starting: bool,
    pub cancelling: bool,
    pub copy: CopyStatus,
    pub draft: String,
    pub error: Option<FormError>,
    pub busy: bool,
    /// The one-time "signed out" toast.
    pub expiry_notice: bool,
    revision: u64,
}

impl WelcomeFlow {
    /// `showAccount`: an account snapshot arrived.
    fn show_account(&mut self, attempt: Option<Attempt>) {
        if self.page == Page::Key || (attempt.is_none() && self.page == Page::Entry) {
            return;
        }
        self.starting = false;
        self.copy = CopyStatus::Idle;
        self.page = match &attempt {
            None => Page::Entry,
            Some(attempt) if attempt.phase == "cancelled" => Page::Entry,
            Some(_) => Page::Account,
        };
        self.attempt = attempt;
    }

    /// The account subscription (`onAccountState`).
    pub fn account_state(&mut self, attempt: Option<Attempt>) {
        self.revision += 1;
        self.show_account(attempt);
    }

    /// "Sign in" / "Sign in again".
    pub fn sign_in(&mut self) -> Effect {
        self.page = Page::Account;
        self.starting = true;
        self.attempt = None;
        self.revision += 1;
        Effect::StartSignIn(self.revision)
    }

    /// `startSignIn` settled (`Err` = it threw). A stale revision is ignored.
    pub fn sign_in_answered(&mut self, revision: u64, answer: Result<Option<Attempt>, ()>) {
        if revision != self.revision {
            return;
        }
        match answer {
            Ok(attempt) => self.show_account(attempt),
            Err(()) => self.starting = false,
        }
    }

    pub fn cancel(&mut self) -> Effect {
        let Some(attempt) = &self.attempt else { return Effect::Nothing };
        if self.cancelling {
            return Effect::Nothing;
        }
        self.cancelling = true;
        self.revision += 1;
        Effect::Cancel { id: attempt.id.clone(), revision: self.revision }
    }

    /// The cancel settled (`Err`: the attempt stays so the cancel can be retried).
    pub fn cancel_answered(&mut self, revision: u64, answer: Result<Option<Attempt>, ()>) {
        self.cancelling = false;
        if let Ok(attempt) = answer {
            if revision == self.revision {
                self.show_account(attempt);
            }
        }
    }

    pub fn copy_link(&mut self) -> Effect {
        match &self.attempt {
            Some(attempt) if attempt.phase == "waiting-browser" && matches!(self.copy, CopyStatus::Idle | CopyStatus::Failed) => {
                self.copy = CopyStatus::Busy;
                Effect::CopyLink(attempt.id.clone())
            }
            _ => Effect::Nothing,
        }
    }

    pub fn copy_answered(&mut self, id: &str, copied: bool) {
        if self.attempt.as_ref().is_some_and(|attempt| attempt.id == id) {
            self.copy = if copied { CopyStatus::Copied } else { CopyStatus::Failed };
        }
    }

    /// The copy feedback timer (2 s) ran out.
    pub fn copy_feedback_done(&mut self) {
        if matches!(self.copy, CopyStatus::Copied | CopyStatus::Failed) {
            self.copy = CopyStatus::Idle;
        }
    }

    /// "Add API Key".
    pub fn open_key(&mut self) -> Effect {
        self.page = Page::Key;
        Effect::FocusInput
    }

    pub fn edit(&mut self, draft: String) {
        self.draft = draft;
        self.error = None;
    }

    /// "Save and continue" (or Enter in the field).
    pub fn save(&mut self) -> Effect {
        if self.busy {
            return Effect::Nothing;
        }
        match validate_key(&self.draft) {
            Err(error) => {
                self.error = Some(error);
                Effect::FocusInput
            }
            Ok(value) => {
                self.busy = true;
                self.error = None;
                Effect::Save(value)
            }
        }
    }

    /// The key write settled (`ok` = stored; the app then enters the workspace).
    pub fn saved(&mut self, ok: bool) {
        self.busy = false;
        if ok {
            self.draft.clear();
        } else {
            self.error = Some(FormError::SaveFailed);
        }
    }

    /// "Set up later".
    pub fn skip(&mut self) -> Effect {
        if self.busy {
            return Effect::Nothing;
        }
        self.busy = true;
        Effect::Skip
    }

    pub fn skipped(&mut self, ok: bool) {
        self.busy = false;
        if ok {
            self.draft.clear();
        } else {
            self.error = Some(FormError::ContinueFailed);
        }
    }

    /// "Back to sign in".
    pub fn back(&mut self) {
        if self.busy {
            return;
        }
        self.draft.clear();
        self.error = None;
        self.page = Page::Entry;
    }

    /// The attempt's display phase.
    pub fn phase(&self) -> &str {
        if self.starting { "initializing" } else { self.attempt.as_ref().map_or("failed", |attempt| attempt.phase.as_str()) }
    }

    fn waiting(&self) -> bool {
        self.phase() == "waiting-browser"
    }

    fn failed(&self) -> bool {
        matches!(self.phase(), "expired" | "failed")
    }

    /// The account page's heading.
    pub fn account_title(&self, m: &DesktopMessages) -> &'static str {
        match self.phase() {
            "initializing" => m.welcomeAuthStarting,
            "waiting-browser" => m.welcomeAuthWaiting,
            "expired" => m.welcomeAuthExpired,
            "failed" => m.welcomeAuthFailed,
            _ => m.welcomeAuthExchanging,
        }
    }

    /// The account page's description line, when shown.
    pub fn account_description(&self, m: &DesktopMessages) -> Option<&'static str> {
        if self.waiting() {
            Some(m.welcomeAuthWaitingDescription)
        } else if self.phase() == "expired" {
            Some(m.welcomeAuthExpiredDescription)
        } else {
            None
        }
    }

    /// The visible buttons, in DOM order.
    pub fn buttons(&self, m: &DesktopMessages) -> Vec<Button> {
        let mut buttons = Vec::new();
        match self.page {
            Page::Account => {
                let failed = self.failed();
                if self.waiting() {
                    let label = match self.copy {
                        CopyStatus::Copied => m.welcomeAuthCopied,
                        CopyStatus::Failed => m.welcomeAuthCopyFailed,
                        _ => m.welcomeAuthCopyLink,
                    };
                    buttons.push(Button::new(ButtonId::AuthCopy, label, matches!(self.copy, CopyStatus::Busy | CopyStatus::Copied)));
                }
                if !failed {
                    // A spinner button labelled for screen readers.
                    buttons.push(Button::new(ButtonId::AuthLoading, m.welcomeAuthExchanging, true));
                } else {
                    buttons.push(Button::new(ButtonId::AuthRetry, m.welcomeAuthRetry, false));
                    buttons.push(Button::new(ButtonId::AuthApiKey, m.welcomeApiKey, false));
                }
                if !failed {
                    let phase = self.phase();
                    let disabled = self.cancelling
                        || phase == "committing"
                        || phase == "succeeded"
                        || (phase == "initializing" && self.attempt.is_none());
                    buttons.push(Button::new(ButtonId::AuthCancel, m.welcomeAuthCancel, disabled));
                }
            }
            Page::Entry => {
                buttons.push(Button::new(ButtonId::SignIn, m.welcomeSignIn, false));
                buttons.push(Button::new(ButtonId::ApiKey, m.welcomeApiKey, false));
            }
            Page::Key => {
                buttons.push(Button::new(ButtonId::SaveKey, m.welcomeKeySave, self.busy || js_trim(&self.draft).is_empty()));
                buttons.push(Button::new(ButtonId::SkipKey, m.welcomeKeyLater, self.busy));
                buttons.push(Button::new(ButtonId::BackToLogin, m.welcomeKeyBack, self.busy));
            }
        }
        buttons
    }

    /// The page's text in the original test's order (`copy()` in
    /// welcome-renderer.client.spec.tsx): window title, brand, heading,
    /// page lines, visible buttons (`[disabled]` marked), then a blank line.
    pub fn copy(&self, m: &DesktopMessages) -> String {
        let mut lines: Vec<String> = vec![m.welcomeTitle.into(), m.welcomeBrand.into()];
        match self.page {
            Page::Entry => {
                lines.push(format!("{}{}{}", m.welcomeTaglineBefore, m.welcomeTaglineBrand, m.welcomeTaglineAfter));
                lines.push(m.welcomeDescription.into());
            }
            Page::Key => {
                lines.push(m.welcomeKeyTitle.into());
                lines.push(m.welcomeKeyDescription.into());
                lines.push(format!("{} [password]", m.welcomeKeyPlaceholder));
            }
            Page::Account => lines.push(self.account_title(m).into()),
        }
        for button in self.buttons(m) {
            lines.push(if button.disabled { format!("{} [disabled]", button.label) } else { button.label.to_owned() });
        }
        lines.push(String::new());
        lines.join("\n")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonId {
    AuthCopy,
    AuthLoading,
    AuthRetry,
    AuthApiKey,
    AuthCancel,
    SignIn,
    ApiKey,
    SaveKey,
    SkipKey,
    BackToLogin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Button {
    pub id: ButtonId,
    pub label: &'static str,
    pub disabled: bool,
    /// The primary (filled) style.
    pub primary: bool,
}

impl Button {
    fn new(id: ButtonId, label: &'static str, disabled: bool) -> Self {
        let primary = matches!(id, ButtonId::AuthLoading | ButtonId::AuthRetry | ButtonId::SignIn | ButtonId::SaveKey);
        Self { id, label, disabled, primary }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ported_runtime::desktop_locale::{self, DesktopMessages};

    fn attempt(id: &str, phase: &str) -> Option<Attempt> {
        Some(Attempt { id: id.into(), phase: phase.into() })
    }

    fn languages() -> [(&'static str, &'static DesktopMessages); 2] {
        [("en", desktop_locale::resolve("en").messages), ("zh-CN", desktop_locale::resolve("zh-CN").messages)]
    }

    // Recorded by the original (apps/desktop/tests/expected/welcome/*.expected.txt).
    const EN: &str = "DeepSeek Harness\nDeepSeek Harness\nWelcome to DeepSeek Harness\nBuild potential. Explore intelligence.\nSign in\nAdd API Key\n";
    const EN_KEY: &str = "DeepSeek Harness\nDeepSeek Harness\nAdd an API key to get started\nConfigure official DeepSeek models to start using Harness\nEnter API key [password]\nSave and continue [disabled]\nSet up later\nBack to sign in\n";
    const EN_WAITING: &str = "DeepSeek Harness\nDeepSeek Harness\nBrowser didn’t open automatically?\nCopy sign-in link\nCompleting sign in… [disabled]\nCancel\nCopy the sign-in link and open it in your browser to sign in.\n";
    const EN_TIMEOUT: &str = "DeepSeek Harness\nDeepSeek Harness\nSign in timed out\nSign in again\nAdd API Key\nSign in again to continue\n";
    const ZH: &str = "DeepSeek Harness\nDeepSeek Harness\n欢迎使用 DeepSeek Harness\n组装无限可能，共探智能上限\n登录\n添加 API Key\n";

    #[test]
    fn the_pages_match_the_original_recordings() {
        let en = desktop_locale::resolve("en").messages;
        let mut flow = WelcomeFlow::default();
        assert_eq!(flow.copy(en), EN);
        assert_eq!(flow.copy(desktop_locale::resolve("zh-CN").messages), ZH);
        assert_eq!(flow.open_key(), Effect::FocusInput);
        assert_eq!(flow.copy(en), EN_KEY);

        let mut flow = WelcomeFlow::default();
        flow.account_state(attempt("waiting", "waiting-browser"));
        assert_eq!(flow.copy(en) + flow.account_description(en).unwrap() + "\n", EN_WAITING);

        let mut flow = WelcomeFlow::default();
        flow.account_state(attempt("expired", "expired"));
        assert_eq!(flow.copy(en) + flow.account_description(en).unwrap() + "\n", EN_TIMEOUT);
    }

    #[test]
    fn every_language_has_the_same_shape() {
        for (_, m) in languages() {
            let flow = WelcomeFlow::default();
            assert_eq!(flow.copy(m).lines().count(), 6);
            assert!(flow.copy(m).contains(m.welcomeSignIn));
        }
    }

    #[test]
    fn key_rules_follow_save_key() {
        assert_eq!(validate_key("  sk-abc123 \n"), Ok("sk-abc123".into()));
        assert_eq!(validate_key(""), Err(FormError::Blank));
        assert_eq!(validate_key("  \u{feff} "), Err(FormError::Blank));
        for invalid in ["sk abc", "DEEPSEEK_API_KEY=sk-1", "A=b", "\"sk-1\"", "'sk-1'", "`sk-1`", "\"", "sk-é", "sk\t1"] {
            assert_eq!(validate_key(invalid), Err(FormError::Invalid), "{invalid:?}");
        }
        // Not an assignment: lower-case name, `==`, or nothing after `=`.
        for valid in ["a=b", "A==b", "A=", "\"sk-1'", "sk-\"1\""] {
            assert!(validate_key(valid).is_ok(), "{valid:?}");
        }
    }

    #[test]
    fn saving_validates_then_waits_for_the_write() {
        let en = desktop_locale::resolve("en").messages;
        let mut flow = WelcomeFlow::default();
        flow.open_key();
        assert_eq!(flow.save(), Effect::FocusInput);
        assert_eq!(flow.error, Some(FormError::Blank));
        flow.edit("KEY=value".into());
        assert_eq!(flow.error, None);
        assert_eq!(flow.save(), Effect::FocusInput);
        assert_eq!(flow.error.unwrap().text(en), en.welcomeKeyInvalid);
        flow.edit(" sk-1 ".into());
        assert_eq!(flow.save(), Effect::Save("sk-1".into()));
        // Busy: a second submit, skip and back do nothing; every button is disabled.
        assert_eq!(flow.save(), Effect::Nothing);
        assert_eq!(flow.skip(), Effect::Nothing);
        flow.back();
        assert_eq!(flow.page, Page::Key);
        assert!(flow.buttons(en).iter().all(|button| button.disabled));
        flow.saved(false);
        assert_eq!(flow.error, Some(FormError::SaveFailed));
        assert_eq!(flow.draft, " sk-1 ");
        assert_eq!(flow.save(), Effect::Save("sk-1".into()));
        flow.saved(true);
        assert_eq!(flow.draft, "");
    }

    #[test]
    fn skip_and_back() {
        let mut flow = WelcomeFlow::default();
        flow.open_key();
        flow.edit("draft".into());
        assert_eq!(flow.skip(), Effect::Skip);
        flow.skipped(false);
        assert_eq!(flow.error, Some(FormError::ContinueFailed));
        flow.back();
        assert_eq!((flow.page, flow.draft.as_str(), flow.error), (Page::Entry, "", None));
    }

    #[test]
    fn sign_in_shows_progress_then_the_answer() {
        let en = desktop_locale::resolve("en").messages;
        let mut flow = WelcomeFlow::default();
        let Effect::StartSignIn(revision) = flow.sign_in() else { panic!() };
        assert_eq!(flow.page, Page::Account);
        assert_eq!(flow.account_title(en), en.welcomeAuthStarting);
        // Cancel is disabled until the attempt has an id.
        let cancel = flow.buttons(en).into_iter().find(|b| b.id == ButtonId::AuthCancel).unwrap();
        assert!(cancel.disabled);
        // The service is unavailable (this port): the page shows the failure with retry and key.
        flow.sign_in_answered(revision, Err(()));
        assert_eq!(flow.account_title(en), en.welcomeAuthFailed);
        let ids: Vec<_> = flow.buttons(en).iter().map(|b| b.id).collect();
        assert_eq!(ids, [ButtonId::AuthRetry, ButtonId::AuthApiKey]);
        // A stale answer is ignored.
        let Effect::StartSignIn(second) = flow.sign_in() else { panic!() };
        flow.sign_in_answered(revision, Ok(attempt("old", "waiting-browser")));
        assert!(flow.starting);
        flow.sign_in_answered(second, Ok(attempt("a", "waiting-browser")));
        assert_eq!(flow.copy_link(), Effect::CopyLink("a".into()));
        assert_eq!(flow.copy_link(), Effect::Nothing);
        flow.copy_answered("a", true);
        assert_eq!(flow.buttons(en)[0].label, en.welcomeAuthCopied);
        flow.copy_feedback_done();
        assert_eq!(flow.copy, CopyStatus::Idle);
        // A cancelled attempt returns to the entry page.
        let Effect::Cancel { id, revision } = flow.cancel() else { panic!() };
        assert_eq!(id, "a");
        flow.cancel_answered(revision, Ok(attempt("a", "cancelled")));
        assert_eq!(flow.page, Page::Entry);
    }

    #[test]
    fn account_snapshots_do_not_leave_the_key_page() {
        let mut flow = WelcomeFlow::default();
        flow.account_state(None);
        assert_eq!(flow.page, Page::Entry);
        flow.open_key();
        flow.account_state(attempt("x", "waiting-browser"));
        assert_eq!(flow.page, Page::Key);
        assert_eq!(Attempt::from_view(&serde_json::json!({"attempt": {"id": "i", "phase": "expired"}})), attempt("i", "expired"));
        assert_eq!(Attempt::from_view(&serde_json::json!({"attempt": null})), None);
    }
}
