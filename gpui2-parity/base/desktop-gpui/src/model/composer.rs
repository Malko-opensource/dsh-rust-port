//! The composer's logic (toolkit-free): the plain-message part of the
//! original's submit machine (packages/client/ui-conversation/src/client/
//! input/machine.ts) and InputBar's primary action, label and placeholder
//! (skeleton/InputBar.tsx).
//!
//! Not in this slice (gpui3 brief): `/` commands (adjudicating, claimed,
//! submitting), input triggers and references, attachments and uploads,
//! queue edits and steering the whole queue, retry ("Continue generating"),
//! plan mode, subagent sessions. Enter while a turn runs queues the message
//! (`mode: queue`, the original's default busy-Enter mode).

/// A submit attempt (`SubmitAttempt`): its sequence number and the draft it carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attempt {
    pub seq: u64,
    pub draft: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    Plain,
    /// The message waits for the Host to accept it.
    Sending(Attempt),
}

/// What the machine asks its owner to do (`InputEffect`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Send the draft (`default-sink`).
    Send(Attempt),
    /// The Host accepted it: clear the draft (`commit-draft`).
    CommitDraft,
    /// A notice for the owner (`notice`): an error, or the outcome's text.
    Notice { error: bool, text: String },
}

/// How a send settled (`sink-settled`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Settled {
    /// Accepted; an optional informational text.
    Accepted(Option<String>),
    /// Refused by the Host without a message (the draft returns unchanged).
    Refused,
    /// Failed with a message.
    Failed(String),
}

#[derive(Clone, Debug)]
pub struct SubmitMachine {
    pub phase: Phase,
    next_seq: u64,
}

impl Default for SubmitMachine {
    fn default() -> Self {
        SubmitMachine { phase: Phase::Plain, next_seq: 1 }
    }
}

impl SubmitMachine {
    /// Enter (or the send button) with the current draft.
    pub fn enter(&mut self, draft: &str) -> Vec<Effect> {
        if self.phase != Phase::Plain || draft.trim().is_empty() {
            return Vec::new();
        }
        let attempt = Attempt { seq: self.next_seq, draft: draft.to_owned() };
        self.next_seq += 1;
        self.phase = Phase::Sending(attempt.clone());
        vec![Effect::Send(attempt)]
    }

    /// The send settled; a stale attempt is dropped.
    pub fn settled(&mut self, attempt: &Attempt, outcome: Settled) -> Vec<Effect> {
        if self.phase != Phase::Sending(attempt.clone()) {
            return Vec::new();
        }
        self.phase = Phase::Plain;
        match outcome {
            Settled::Accepted(text) => {
                let mut effects = vec![Effect::CommitDraft];
                if let Some(text) = text {
                    effects.push(Effect::Notice { error: false, text });
                }
                effects
            }
            Settled::Refused => Vec::new(),
            Settled::Failed(text) => vec![Effect::Notice { error: true, text }],
        }
    }

    /// The composer was released (Session closed): a later settle is dropped.
    pub fn release(&mut self) {
        self.phase = Phase::Plain;
    }

    pub fn sending(&self) -> bool {
        matches!(self.phase, Phase::Sending(_))
    }
}

/// The Session facts the input bar reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BarFacts {
    /// A Session is open and its conversation is live (followed).
    pub live: bool,
    /// The Session was removed.
    pub removed: bool,
    /// A pending interaction (an approval) takes the composer's place.
    pub blocked: bool,
    /// A turn is running.
    pub running: bool,
    /// The draft is empty (whitespace only).
    pub empty: bool,
    /// The submit machine is sending.
    pub sending: bool,
    /// A stop request is in flight.
    pub stopping: bool,
}

/// The primary button's action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Primary {
    Send,
    Stop,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bar {
    pub primary: Primary,
    pub primary_label: &'static str,
    pub primary_disabled: bool,
    /// The input accepts text.
    pub editable: bool,
    pub placeholder: &'static str,
    /// The separate Stop button shown while a message is sending into a
    /// running turn (`interruptible`).
    pub interrupt: bool,
}

/// The `en` copy of the input bar.
pub mod copy {
    pub const STOP: &str = "Stop generating";
    pub const SEND: &str = "Send message";
    pub const SENDING: &str = "Sending message";
    pub const QUEUE: &str = "Queue message";
    pub const PLACEHOLDER: &str = "Message or run a task, / commands, @ files or sessions";
    pub const UNAVAILABLE: &str = "Session unavailable";
}

/// InputBar's primary action, label, disabled states and placeholder.
pub fn bar(facts: BarFacts) -> Bar {
    let disabled = facts.removed || !facts.live || facts.blocked;
    let primary_stops = facts.running && !facts.sending && (facts.empty || facts.blocked);
    let primary_disabled = if primary_stops { facts.stopping } else { facts.empty || disabled || facts.sending };
    let primary_label = if primary_stops {
        copy::STOP
    } else if facts.sending {
        copy::SENDING
    } else if facts.running && !disabled && !facts.empty {
        copy::QUEUE
    } else {
        copy::SEND
    };
    Bar {
        primary: if primary_stops { Primary::Stop } else { Primary::Send },
        primary_label,
        primary_disabled,
        editable: facts.live && !disabled && !facts.sending,
        placeholder: if disabled { copy::UNAVAILABLE } else { copy::PLACEHOLDER },
        interrupt: facts.running && facts.sending,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ui-conversation/tests/submit-machine.client.spec.ts, plain-message cases.
    #[test]
    fn empty_drafts_produce_nothing() {
        let mut machine = SubmitMachine::default();
        assert!(machine.enter("").is_empty());
        assert!(machine.enter("  \n ").is_empty());
        assert_eq!(machine.phase, Phase::Plain);
    }

    #[test]
    fn a_message_stays_until_the_host_accepts_it() {
        let mut machine = SubmitMachine::default();
        let effects = machine.enter("hello");
        let [Effect::Send(attempt)] = effects.as_slice() else { panic!("{effects:?}") };
        assert_eq!(attempt.draft, "hello");
        assert!(machine.sending());
        assert!(machine.enter("again").is_empty());
        assert_eq!(machine.settled(attempt, Settled::Accepted(None)), vec![Effect::CommitDraft]);
        assert_eq!(machine.phase, Phase::Plain);
    }

    #[test]
    fn refused_or_failed_messages_return_to_editing() {
        let mut machine = SubmitMachine::default();
        let Effect::Send(refused) = machine.enter("kept").remove(0) else { panic!() };
        assert!(machine.settled(&refused, Settled::Refused).is_empty());
        assert_eq!(machine.phase, Phase::Plain);
        let Effect::Send(failed) = machine.enter("kept").remove(0) else { panic!() };
        assert_eq!(machine.settled(&failed, Settled::Failed("offline".into())), vec![Effect::Notice { error: true, text: "offline".into() }]);
        let Effect::Send(informed) = machine.enter("sent").remove(0) else { panic!() };
        assert_eq!(
            machine.settled(&informed, Settled::Accepted(Some("queued".into()))),
            vec![Effect::CommitDraft, Effect::Notice { error: false, text: "queued".into() }]
        );
        // A second settle of the same attempt is stale.
        assert!(machine.settled(&informed, Settled::Accepted(None)).is_empty());
    }

    #[test]
    fn a_released_attempt_settles_nothing() {
        let mut machine = SubmitMachine::default();
        let Effect::Send(attempt) = machine.enter("x").remove(0) else { panic!() };
        machine.release();
        assert!(machine.settled(&attempt, Settled::Accepted(None)).is_empty());
        let Effect::Send(next) = machine.enter("y").remove(0) else { panic!() };
        assert_ne!(next.seq, attempt.seq);
        // The stale settle does not finish the newer attempt.
        assert!(machine.settled(&attempt, Settled::Accepted(None)).is_empty());
        assert!(machine.sending());
    }

    fn live() -> BarFacts {
        BarFacts { live: true, empty: true, ..Default::default() }
    }

    // InputBar.tsx primaryStops / primaryDisabled / primaryLabel / placeholder.
    #[test]
    fn primary_action_follows_the_session() {
        let idle = bar(live());
        assert_eq!((idle.primary, idle.primary_label, idle.primary_disabled), (Primary::Send, copy::SEND, true));
        assert!(idle.editable);
        assert_eq!(idle.placeholder, copy::PLACEHOLDER);

        let typed = bar(BarFacts { empty: false, ..live() });
        assert_eq!((typed.primary, typed.primary_disabled), (Primary::Send, false));

        let running = bar(BarFacts { running: true, ..live() });
        assert_eq!((running.primary, running.primary_label, running.primary_disabled), (Primary::Stop, copy::STOP, false));
        let stopping = bar(BarFacts { running: true, stopping: true, ..live() });
        assert!(stopping.primary_disabled);

        let queued = bar(BarFacts { running: true, empty: false, ..live() });
        assert_eq!((queued.primary, queued.primary_label, queued.primary_disabled), (Primary::Send, copy::QUEUE, false));

        let sending = bar(BarFacts { sending: true, empty: false, ..live() });
        assert_eq!((sending.primary_label, sending.primary_disabled, sending.editable), (copy::SENDING, true, false));
        assert!(!sending.interrupt);
        assert!(bar(BarFacts { sending: true, running: true, empty: false, ..live() }).interrupt);

        // An approval blocks input but a running turn keeps Stop.
        let blocked = bar(BarFacts { blocked: true, running: true, empty: false, ..live() });
        assert_eq!((blocked.primary, blocked.editable, blocked.placeholder), (Primary::Stop, false, copy::UNAVAILABLE));

        let gone = bar(BarFacts { removed: true, empty: false, ..live() });
        assert_eq!((gone.primary_disabled, gone.editable, gone.placeholder), (true, false, copy::UNAVAILABLE));
        let unfollowed = bar(BarFacts { live: false, empty: false, ..Default::default() });
        assert!(unfollowed.primary_disabled && !unfollowed.editable);
    }
}
