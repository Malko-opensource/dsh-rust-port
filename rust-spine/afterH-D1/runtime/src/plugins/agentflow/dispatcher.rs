//! One goal dispatcher per agent: the original's single-threaded,
//! synchronous dispatch (goal index.ts:609, core/agent dispatch.ts:127) for
//! one agent's goal state, activation and `goal/changed` delivery.
//!
//! The thread that holds an agent's dispatcher runs mutation, revision
//! check, durable append, activation and observers as one plain call stack;
//! a nested call from an observer on that thread is a direct recursive call
//! (depth-first). Other threads wait until the holder gives it up. No mutex
//! is held across a callback.
//!
//! While the holder runs observer callbacks it lends the dispatcher: any
//! thread may then take it (one at a time), as a synchronous nested call
//! would in JavaScript, so a callback that starts and joins a worker which
//! mutates the same agent does not hang. The holder takes it back when the
//! callback returns.
//!
//! While the holder publishes the agent's `goal/change` (the append and the
//! activation edge it carries), a mutation entering the dispatcher by
//! nesting, borrowing or a cycle fails as the pinned Session's nested append
//! does (session index.ts:659). Other threads simply wait.
//!
//! The goal's `session/event` listener never waits: on the holding thread it
//! runs inline, on a free dispatcher it takes it, and otherwise it leaves the
//! event in the dispatcher's inbox. A turn applies the inbox when it starts
//! and again before it gives the dispatcher up, checking and releasing under
//! one guard.
//!
//! Cycle guard (the original is single-threaded and cannot form one): when
//! the holder waits, directly or through a chain, on a dispatcher this thread
//! holds, the call runs inline, as the JavaScript re-entry would.
use serde_json::Value;
use std::collections::{HashMap, VecDeque};
use std::sync::{Condvar, Mutex};
use std::thread::ThreadId;

#[derive(Default)]
struct Slot {
    /// The holding thread and its nesting depth.
    holder: Option<(ThreadId, usize)>,
    /// Holders that lent the dispatcher to a callback, innermost last.
    lenders: Vec<(ThreadId, usize)>,
    /// The holder (or the lender) is publishing a `goal/change`.
    publishing: bool,
    /// `goal/change` events delivered on other threads while held.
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
    /// The holding thread re-entered.
    Nested,
    /// A cross-thread cycle: run without the dispatcher.
    Inline,
}

/// A mutation that would re-enter a publishing `goal/change`.
#[derive(Debug)]
pub(super) struct Reentry;

/// One call's hold on an agent's dispatcher.
pub(super) struct Turn<'a> {
    dispatchers: &'a Dispatchers,
    id: String,
    entry: Entry,
    done: bool,
}

/// A lent dispatcher; dropping it takes the dispatcher back.
pub(super) struct Lend<'a> {
    dispatchers: &'a Dispatchers,
    id: String,
    lent: bool,
}

/// A publication mark; dropping it restores the previous one.
pub(super) struct Publishing<'a> {
    dispatchers: &'a Dispatchers,
    id: String,
    previous: Option<bool>,
}

impl Dispatchers {
    fn lock(&self) -> std::sync::MutexGuard<'_, Table> {
        self.table.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn wait<'a>(&self, table: std::sync::MutexGuard<'a, Table>) -> std::sync::MutexGuard<'a, Table> {
        self.released.wait(table).unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Whether `holder` waits, directly or through other holders, on a
    /// dispatcher that `me` holds.
    fn waits_on(table: &Table, mut holder: ThreadId, me: ThreadId) -> bool {
        for _ in 0..=table.waiting.len() {
            let Some(target) = table.waiting.get(&holder) else {
                return false;
            };
            let Some((next, _)) = table.slots.get(target).and_then(|slot| slot.holder) else {
                return false;
            };
            if next == me {
                return true;
            }
            holder = next;
        }
        false
    }

    /// Enter `id`'s dispatcher, waiting while another thread holds it. A
    /// `mutation` that would re-enter a publishing `goal/change` (nested,
    /// borrowed or through a cycle) is refused.
    pub(super) fn acquire(&self, id: &str, mutation: bool) -> Result<Turn<'_>, Reentry> {
        let me = std::thread::current().id();
        let mut table = self.lock();
        loop {
            let slot = table.slots.entry(id.to_owned()).or_default();
            let refused = mutation && slot.publishing;
            let (holder, lent) = (slot.holder, !slot.lenders.is_empty());
            let entry = match holder {
                None if refused && lent => return Err(Reentry),
                None => {
                    table.slots.get_mut(id).expect("slot").holder = Some((me, 1));
                    Entry::First
                }
                Some((holder, _)) if holder == me => {
                    if refused {
                        return Err(Reentry);
                    }
                    if let Some((_, depth)) = table.slots.get_mut(id).expect("slot").holder.as_mut() {
                        *depth += 1;
                    }
                    Entry::Nested
                }
                Some((holder, _)) if Self::waits_on(&table, holder, me) => {
                    if refused {
                        return Err(Reentry);
                    }
                    Entry::Inline
                }
                Some(_) => {
                    table.waiting.insert(me, id.to_owned());
                    table = self.wait(table);
                    table.waiting.remove(&me);
                    continue;
                }
            };
            return Ok(Turn { dispatchers: self, id: id.to_owned(), entry, done: false });
        }
    }

    /// Offer one delivered event: `Some` when this thread may apply it now
    /// (it holds or took the dispatcher), `None` when it was left in the
    /// inbox of the thread that holds it.
    pub(super) fn offer(&self, id: &str, event: &Value) -> Option<Turn<'_>> {
        let me = std::thread::current().id();
        let mut table = self.lock();
        let slot = table.slots.entry(id.to_owned()).or_default();
        let entry = match slot.holder.as_mut() {
            None => {
                slot.holder = Some((me, 1));
                Entry::First
            }
            Some((holder, depth)) if *holder == me => {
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

    /// Lend `id`'s dispatcher to a callback when this thread holds it.
    pub(super) fn lend(&self, id: &str) -> Lend<'_> {
        let me = std::thread::current().id();
        let mut table = self.lock();
        let lent = match table.slots.get_mut(id) {
            Some(slot) if slot.holder.is_some_and(|(holder, _)| holder == me) => {
                let holder = slot.holder.take().expect("held");
                slot.lenders.push(holder);
                true
            }
            _ => false,
        };
        if lent {
            self.released.notify_all();
        }
        Lend { dispatchers: self, id: id.to_owned(), lent }
    }

    /// Mark `id`'s `goal/change` publication when this thread holds it.
    pub(super) fn publishing(&self, id: &str) -> Publishing<'_> {
        let me = std::thread::current().id();
        let mut table = self.lock();
        let previous = match table.slots.get_mut(id) {
            Some(slot) if slot.holder.is_some_and(|(holder, _)| holder == me) => {
                Some(std::mem::replace(&mut slot.publishing, true))
            }
            _ => None,
        };
        Publishing { dispatchers: self, id: id.to_owned(), previous }
    }
}

impl Drop for Lend<'_> {
    /// Take the dispatcher back once the borrower (if any) released it.
    fn drop(&mut self) {
        if !self.lent {
            return;
        }
        let me = std::thread::current().id();
        let mut table = self.dispatchers.lock();
        loop {
            let slot = table.slots.get_mut(&self.id).expect("lent slot");
            if slot.holder.is_none() {
                slot.holder = slot.lenders.pop();
                return;
            }
            table.waiting.insert(me, self.id.clone());
            table = self.dispatchers.wait(table);
            table.waiting.remove(&me);
        }
    }
}

impl Drop for Publishing<'_> {
    fn drop(&mut self) {
        if let Some(previous) = self.previous {
            if let Some(slot) = self.dispatchers.lock().slots.get_mut(&self.id) {
                slot.publishing = previous;
            }
        }
    }
}

impl Turn<'_> {
    /// Apply every inboxed event in delivery order (a held turn only).
    pub(super) fn drain(&self, mut apply: impl FnMut(&Value)) {
        if self.entry == Entry::Inline {
            return;
        }
        loop {
            let next = {
                let mut table = self.dispatchers.lock();
                table.slots.get_mut(&self.id).and_then(|slot| slot.inbox.pop_front())
            };
            match next {
                Some(event) => apply(&event),
                None => return,
            }
        }
    }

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
                    let slot = table.slots.get_mut(&self.id).expect("held slot");
                    match slot.inbox.pop_front() {
                        Some(event) => event,
                        None => {
                            slot.holder = None;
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
        if let Some((_, depth)) = table.slots.get_mut(&self.id).and_then(|slot| slot.holder.as_mut()) {
            *depth -= 1;
        }
    }
}

impl Drop for Turn<'_> {
    /// An unwinding turn gives the dispatcher up without draining; the next
    /// holder drains what is left.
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
                    slot.holder = None;
                }
                self.dispatchers.released.notify_all();
            }
        }
    }
}
