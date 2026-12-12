//! One goal dispatcher per agent: the original's single-threaded,
//! synchronous dispatch (goal index.ts:609, core/agent dispatch.ts:127) for
//! one agent's goal state, activation and `goal/changed` delivery.
//!
//! A thread that owns an agent's dispatcher runs mutation, revision check,
//! durable append, activation and observers as one plain call stack; a
//! nested call from an observer on that thread is a direct recursive call
//! (depth-first). Other threads wait until the owner gives it up. No mutex
//! is held across a callback.
//!
//! The goal's `session/event` listener never waits: on the owning thread it
//! runs inline, on a free dispatcher it takes it, and otherwise it leaves the
//! event in the dispatcher's inbox. The owner drains the inbox before it
//! gives the dispatcher up, checking and releasing under one guard.
//!
//! Cycle guard (the original is single-threaded and cannot form one): when
//! the target's owner waits, directly or through a chain, on a dispatcher
//! this thread owns, the call runs inline, as the JavaScript re-entry would.
use serde_json::Value;
use std::collections::{HashMap, VecDeque};
use std::sync::{Condvar, Mutex};
use std::thread::ThreadId;

#[derive(Default)]
struct Slot {
    /// The owning thread and its nesting depth.
    owner: Option<(ThreadId, usize)>,
    /// `goal/change` events delivered on other threads while owned.
    inbox: VecDeque<Value>,
}

#[derive(Default)]
struct Table {
    slots: HashMap<String, Slot>,
    /// Which agent's dispatcher each blocked thread waits for.
    waiting: HashMap<ThreadId, String>,
}

#[derive(Default)]
pub(super) struct Dispatchers {
    table: Mutex<Table>,
    released: Condvar,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Entry {
    /// This turn took the dispatcher; it drains and releases it.
    First,
    /// The owning thread re-entered.
    Nested,
    /// A cross-thread cycle: run without the dispatcher.
    Inline,
}

/// One call's hold on an agent's dispatcher.
pub(super) struct Turn<'a> {
    dispatchers: &'a Dispatchers,
    id: String,
    entry: Entry,
    done: bool,
}

impl Dispatchers {
    fn lock(&self) -> std::sync::MutexGuard<'_, Table> {
        self.table.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Whether `owner` waits, directly or through other owners, on a
    /// dispatcher that `me` owns.
    fn waits_on(table: &Table, mut owner: ThreadId, me: ThreadId) -> bool {
        for _ in 0..=table.waiting.len() {
            let Some(target) = table.waiting.get(&owner) else {
                return false;
            };
            let Some((next, _)) = table.slots.get(target).and_then(|slot| slot.owner) else {
                return false;
            };
            if next == me {
                return true;
            }
            owner = next;
        }
        false
    }

    /// Enter `id`'s dispatcher, waiting while another thread owns it.
    pub(super) fn acquire(&self, id: &str) -> Turn<'_> {
        let me = std::thread::current().id();
        let mut table = self.lock();
        loop {
            let owner = table.slots.entry(id.to_owned()).or_default().owner;
            let entry = match owner {
                None => {
                    table.slots.get_mut(id).expect("slot").owner = Some((me, 1));
                    Entry::First
                }
                Some((owner, _)) if owner == me => {
                    if let Some((_, depth)) = table.slots.get_mut(id).expect("slot").owner.as_mut() {
                        *depth += 1;
                    }
                    Entry::Nested
                }
                Some((owner, _)) if Self::waits_on(&table, owner, me) => Entry::Inline,
                Some(_) => {
                    table.waiting.insert(me, id.to_owned());
                    table = self.released.wait(table).unwrap_or_else(std::sync::PoisonError::into_inner);
                    table.waiting.remove(&me);
                    continue;
                }
            };
            return Turn { dispatchers: self, id: id.to_owned(), entry, done: false };
        }
    }

    /// Offer one delivered event: `Some` when this thread may apply it now
    /// (it owns or took the dispatcher), `None` when it was left in the
    /// inbox of the thread that owns it.
    pub(super) fn offer(&self, id: &str, event: &Value) -> Option<Turn<'_>> {
        let me = std::thread::current().id();
        let mut table = self.lock();
        let slot = table.slots.entry(id.to_owned()).or_default();
        let entry = match slot.owner.as_mut() {
            None => {
                slot.owner = Some((me, 1));
                Entry::First
            }
            Some((owner, depth)) if *owner == me => {
                *depth += 1;
                Entry::Nested
            }
            Some(_) => {
                slot.inbox.push_back(event.clone());
                return None;
            }
        };
        Some(Turn { dispatchers: self, id: id.to_owned(), entry, done: false })
    }
}

impl Turn<'_> {
    /// End the turn. The first turn applies every inboxed event in delivery
    /// order with `apply`, then releases the dispatcher once the inbox is
    /// empty (both under one guard, so no event is stranded).
    pub(super) fn finish(mut self, mut apply: impl FnMut(&Value)) {
        self.done = true;
        match self.entry {
            Entry::Inline => {}
            Entry::Nested => self.unnest(),
            Entry::First => loop {
                let next = {
                    let mut table = self.dispatchers.lock();
                    let slot = table.slots.get_mut(&self.id).expect("owned slot");
                    match slot.inbox.pop_front() {
                        Some(event) => event,
                        None => {
                            slot.owner = None;
                            self.dispatchers.released.notify_all();
                            return;
                        }
                    }
                };
                apply(&next);
            },
        }
    }

    fn unnest(&self) {
        let mut table = self.dispatchers.lock();
        if let Some((_, depth)) = table.slots.get_mut(&self.id).and_then(|slot| slot.owner.as_mut()) {
            *depth -= 1;
        }
    }
}

impl Drop for Turn<'_> {
    /// An unwinding turn gives the dispatcher up without draining; the next
    /// owner drains what is left.
    fn drop(&mut self) {
        if self.done {
            return;
        }
        match self.entry {
            Entry::Inline => {}
            Entry::Nested => self.unnest(),
            Entry::First => {
                let mut table = self.dispatchers.lock();
                if let Some(slot) = table.slots.get_mut(&self.id) {
                    slot.owner = None;
                }
                self.dispatchers.released.notify_all();
            }
        }
    }
}
