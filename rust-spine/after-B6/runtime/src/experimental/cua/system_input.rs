//! `src/system-input.ts`: per-Session approval for explicit system keyboard and
//! mouse input. A decision lasts for one live Agent (the original keys a
//! `WeakMap` by Agent); the caller drops it with [`SystemInputControl::forget`]
//! when the Agent goes away. The human question goes through a caller-supplied
//! asker (the original's `userQuestions` service); this module only decides.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Mutex;

use super::locales::{Display, SYSTEM_INPUT_DISPLAY};
use super::native_error::NativeError;

/// `String.prototype.trim`: ECMAScript WhiteSpace and LineTerminator (not U+0085).
pub(crate) fn js_trim(text: &str) -> &str {
    text.trim_matches(|c: char| {
        matches!(
            c,
            '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
                ..='\u{200a}'
                    | '\u{2028}'
                    | '\u{2029}'
                    | '\u{202f}'
                    | '\u{205f}'
                    | '\u{3000}'
                    | '\u{feff}'
        )
    })
}

/// The question id the original asks under.
pub const QUESTION_ID: &str = "cua-system-input";
/// The refusal option label.
pub const REJECT_LABEL: &str = "Deny";

/// The approval question (`questions.ask({ questions: [...] })`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub id: &'static str,
    pub question: &'static str,
    pub detail: &'static str,
    /// Option labels, approve first.
    pub options: [&'static str; 2],
    pub approve: &'static str,
    pub reject: &'static str,
    pub display: Display,
}

/// One answer of `result.answers`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    pub id: String,
    pub selected: Vec<String>,
    pub custom: Option<String>,
}

/// Why an ask ended without answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AskError<E> {
    /// `UserQuestionError` with code `ASK_CANCELLED` (the user dismissed it).
    Cancelled,
    /// The caller's abort signal fired (`signal.throwIfAborted()`).
    Aborted,
    /// Any other failure, propagated unchanged.
    Other(E),
}

/// A failed preparation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApproveError<E> {
    Native(NativeError),
    Aborted,
    Other(E),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Decision {
    Asking,
    Granted(bool),
}

/// The per-call route (`resolve`'s result).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route {
    pub use_system_input: bool,
    /// `prepare` is present: [`SystemInputControl::approve`] must succeed before input.
    pub needs_approval: bool,
}

/// `SystemInputControl`, keyed by the caller's Agent identity.
pub struct SystemInputControl<K> {
    require_approval: bool,
    decisions: Mutex<HashMap<K, Decision>>,
}

/// The approval question as the original builds it.
pub fn question() -> Question {
    let display = SYSTEM_INPUT_DISPLAY;
    let approve = display.approve.en();
    Question {
        id: QUESTION_ID,
        question: display.question.en(),
        detail: display.detail.en(),
        options: [approve, REJECT_LABEL],
        approve,
        reject: REJECT_LABEL,
        display,
    }
}

impl<K: Eq + Hash + Clone> SystemInputControl<K> {
    pub fn new(require_approval: bool) -> Self {
        Self {
            require_approval,
            decisions: Mutex::new(HashMap::new()),
        }
    }

    /// `resolve(agent, requested)`; `subagent` is `agent.session.header.origin === 'subagent'`.
    ///
    /// # Errors
    /// `SYSTEM_INPUT_UNAVAILABLE` for a delegated task that requests system input.
    pub fn resolve(
        &self,
        agent: &K,
        subagent: bool,
        requested: bool,
    ) -> Result<Route, NativeError> {
        if !requested {
            return Ok(Route {
                use_system_input: false,
                needs_approval: false,
            });
        }
        if subagent {
            return Err(NativeError::new(
                "SYSTEM_INPUT_UNAVAILABLE",
                "Delegated tasks cannot control the system keyboard or mouse. Use a window-directed action or report the required system input to the main task.",
            ));
        }
        let granted = self.lock().get(agent) == Some(&Decision::Granted(true));
        Ok(Route {
            use_system_input: true,
            needs_approval: self.require_approval && !granted,
        })
    }

    /// The `prepare` step: ask once per Agent, then reuse the decision.
    /// `ask` is `None` when no human answerer is available. `aborted` reads the call's signal.
    ///
    /// # Errors
    /// `SYSTEM_INPUT_PENDING`, `SYSTEM_INPUT_APPROVAL_UNAVAILABLE`,
    /// `SYSTEM_INPUT_APPROVAL_CANCELLED`, `SYSTEM_INPUT_DENIED`, an abort, or the asker's failure.
    pub fn approve<E>(
        &self,
        agent: &K,
        aborted: &dyn Fn() -> bool,
        ask: Option<&mut dyn FnMut(&Question) -> Result<Vec<Answer>, AskError<E>>>,
    ) -> Result<(), ApproveError<E>> {
        if aborted() {
            return Err(ApproveError::Aborted);
        }
        // Read the decision and claim the prompt under one lock, as the original
        // claims `asking` before it yields.
        let (decision, ask) = {
            let mut decisions = self.lock();
            match decisions.get(agent).copied() {
                Some(Decision::Asking) => {
                    return Err(ApproveError::Native(NativeError::new(
                        "SYSTEM_INPUT_PENDING",
                        "Wait for the outstanding system input request",
                    )))
                }
                Some(Decision::Granted(granted)) => (Some(granted), None),
                None => {
                    let Some(ask) = ask else {
                        return Err(ApproveError::Native(NativeError::new(
                            "SYSTEM_INPUT_APPROVAL_UNAVAILABLE",
                            "No human answerer is available for system input",
                        )));
                    };
                    decisions.insert(agent.clone(), Decision::Asking);
                    (None, Some(ask))
                }
            }
        };
        let granted = match (decision, ask) {
            (Some(granted), _) => granted,
            (None, None) => unreachable!("an unanswered decision always claims the asker"),
            (None, Some(ask)) => {
                let question = question();
                let outcome = ask(&question).and_then(|answers| {
                    if aborted() {
                        Err(AskError::Aborted)
                    } else {
                        Ok(answers)
                    }
                });
                match outcome {
                    Ok(answers) => {
                        let granted = matches!(answers.as_slice(), [answer]
                            if answer.id == QUESTION_ID
                                && answer.custom.as_deref().is_none_or(|c| js_trim(c).is_empty())
                                && answer.selected.len() == 1
                                && answer.selected[0] == question.approve);
                        self.lock()
                            .insert(agent.clone(), Decision::Granted(granted));
                        granted
                    }
                    Err(error) => {
                        self.lock().remove(agent);
                        return Err(match error {
                            AskError::Cancelled => ApproveError::Native(NativeError::new(
                                "SYSTEM_INPUT_APPROVAL_CANCELLED",
                                "The system input request was dismissed. Continue without system input unless the user asks to reconsider",
                            )),
                            AskError::Aborted => ApproveError::Aborted,
                            AskError::Other(error) => ApproveError::Other(error),
                        });
                    }
                }
            }
        };
        if granted {
            Ok(())
        } else {
            Err(ApproveError::Native(NativeError::new(
                "SYSTEM_INPUT_DENIED",
                "The user declined system input for this session. No input was sent. Use non-system actions.",
            )))
        }
    }

    /// Drop an Agent's decision (the `WeakMap` entry dies with the Agent).
    pub fn forget(&self, agent: &K) {
        self.lock().remove(agent);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<K, Decision>> {
        self.decisions
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Ask<'a> = &'a mut dyn FnMut(&Question) -> Result<Vec<Answer>, AskError<String>>;

    fn answer(label: &str) -> Vec<Answer> {
        vec![Answer {
            id: QUESTION_ID.into(),
            selected: vec![label.into()],
            custom: None,
        }]
    }

    fn code(error: ApproveError<String>) -> String {
        match error {
            ApproveError::Native(error) => error.code,
            other => format!("{other:?}"),
        }
    }

    // cua-macos/tests/provider-lifecycle.spec.ts:1184-1390 (system input decisions).
    #[test]
    fn asks_once_per_agent_and_keeps_the_decision() {
        let control = SystemInputControl::new(true);
        let never = || false;
        assert_eq!(
            control.resolve(&1, false, false).unwrap(),
            Route {
                use_system_input: false,
                needs_approval: false
            }
        );
        assert!(control.resolve(&1, false, true).unwrap().needs_approval);
        let mut asked = 0;
        let mut allow = |q: &Question| {
            asked += 1;
            assert_eq!(q.options, ["Allow for this session", "Deny"]);
            assert_eq!(
                q.question,
                "Allow the agent to directly control your keyboard and mouse?"
            );
            Ok(answer(q.approve))
        };
        control
            .approve::<String>(&1, &never, Some(&mut allow as Ask))
            .unwrap();
        assert_eq!(
            control.resolve(&1, false, true).unwrap(),
            Route {
                use_system_input: true,
                needs_approval: false
            }
        );
        assert_eq!(asked, 1);

        let mut prompts = 0;
        let mut deny = |_: &Question| {
            prompts += 1;
            Ok(answer("Deny"))
        };
        for _ in 0..2 {
            let error = control.approve::<String>(&2, &never, Some(&mut deny as Ask));
            assert_eq!(code(error.unwrap_err()), "SYSTEM_INPUT_DENIED");
        }
        assert_eq!(prompts, 1, "a denial is asked once and then reused");
        // U+0085 is not ECMAScript whitespace: a custom answer containing it denies.
        let mut next_line = |_: &Question| {
            Ok(vec![Answer {
                custom: Some("\u{85}".into()),
                ..answer("Allow for this session")[0].clone()
            }])
        };
        assert_eq!(
            code(
                control
                    .approve::<String>(&5, &never, Some(&mut next_line as Ask))
                    .unwrap_err()
            ),
            "SYSTEM_INPUT_DENIED"
        );
        let mut spaces = |_: &Question| {
            Ok(vec![Answer {
                custom: Some("\u{feff}\u{3000} ".into()),
                ..answer("Allow for this session")[0].clone()
            }])
        };
        control
            .approve::<String>(&6, &never, Some(&mut spaces as Ask))
            .unwrap();
        let mut custom = |_: &Question| {
            Ok(vec![Answer {
                custom: Some("only once".into()),
                ..answer("Allow for this session")[0].clone()
            }])
        };
        assert_eq!(
            code(
                control
                    .approve::<String>(&3, &never, Some(&mut custom as Ask))
                    .unwrap_err()
            ),
            "SYSTEM_INPUT_DENIED"
        );
    }

    #[test]
    fn refuses_subagents_pending_cancelled_and_unavailable_requests() {
        let control = SystemInputControl::new(true);
        let never = || false;
        assert_eq!(
            control.resolve(&1, true, true).unwrap_err().code,
            "SYSTEM_INPUT_UNAVAILABLE"
        );
        assert_eq!(
            code(control.approve::<String>(&1, &never, None).unwrap_err()),
            "SYSTEM_INPUT_APPROVAL_UNAVAILABLE"
        );
        let mut cancel = |_: &Question| Err(AskError::Cancelled);
        assert_eq!(
            code(
                control
                    .approve::<String>(&1, &never, Some(&mut cancel as Ask))
                    .unwrap_err()
            ),
            "SYSTEM_INPUT_APPROVAL_CANCELLED"
        );
        // A dismissed request is forgotten; while one is outstanding, others wait.
        let inner = &control;
        let mut nested = |_: &Question| {
            let mut unused = |_: &Question| Ok(answer("Deny"));
            let pending = inner
                .approve::<String>(&1, &|| false, Some(&mut unused as Ask))
                .unwrap_err();
            assert_eq!(code(pending), "SYSTEM_INPUT_PENDING");
            Err(AskError::Other("boom".into()))
        };
        assert_eq!(
            control
                .approve::<String>(&1, &never, Some(&mut nested as Ask))
                .unwrap_err(),
            ApproveError::Other("boom".into())
        );
        assert!(control.resolve(&1, false, true).unwrap().needs_approval);
        let without = SystemInputControl::<u8>::new(false);
        assert!(!without.resolve(&1, false, true).unwrap().needs_approval);
        assert_eq!(
            control.approve::<String>(&4, &|| true, None).unwrap_err(),
            ApproveError::Aborted
        );
    }
}
