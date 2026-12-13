//! Windows guest input routing. The transition tables come from the pinned
//! Electron handler. This state belongs to one focused browser controller.
use crate::shortcut_config::PhysicalBinding;
use std::collections::{BTreeSet, HashMap};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Role {
    Press,
    Repeat,
}
#[derive(Clone, Copy)]
enum Dispatch {
    None,
    Single,
    Pair,
}
#[derive(Clone, Copy)]
struct Step {
    handled: bool,
    dispatch: Dispatch,
    held: bool,
    keep_peers: bool,
    consumed: Option<Role>,
    repeat_peer: bool,
}
include!("guest_key_policy.rs");

#[derive(Default)]
pub struct GuestKeyRouter {
    dead: bool,
    held: BTreeSet<String>,
    consumed: HashMap<String, Role>,
    frame: Option<usize>,
    revision: String,
    modifiers: Option<u8>,
}
pub struct KeyInput<'a> {
    pub code: &'a str,
    pub down: bool,
    pub repeat: bool,
    pub modifier: bool,
    pub modifiers: u8,
    pub dead: bool,
    pub composing: bool,
    pub altgr: bool,
}
pub struct KeyAction {
    pub handled: bool,
    pub binding: Option<PhysicalBinding>,
}

impl GuestKeyRouter {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn route(
        &mut self,
        input: &KeyInput<'_>,
        frame: usize,
        revision: &str,
        recording: bool,
        matches: impl Fn(&PhysicalBinding) -> bool,
    ) -> KeyAction {
        let guard = bit(input.down, 0)
            | bit(input.dead, 1)
            | bit(self.dead, 2)
            | bit(input.composing, 3)
            | bit(input.altgr, 4)
            | bit(recording, 5);
        let guard = GUARD[guard];
        self.dead = guard & 2 != 0;
        if guard & 1 != 0 {
            self.held.clear();
            self.consumed.clear();
            return KeyAction {
                handled: false,
                binding: None,
            };
        }
        // WebView2 can omit modifier-only events. A changed modifier snapshot
        // also invalidates a held chord, just as a delivered modifier event does.
        if self.frame != Some(frame)
            || self.revision != revision
            || self.modifiers != Some(input.modifiers)
        {
            self.held.clear();
            self.frame = Some(frame);
            self.revision.clear();
            self.revision.push_str(revision);
            self.modifiers = Some(input.modifiers);
        }
        let already = self.held.contains(input.code);
        let peers = self.held.len() - usize::from(already);
        let peer = if peers == 1 {
            self.held
                .iter()
                .find(|code| code.as_str() != input.code)
                .cloned()
        } else {
            None
        };
        let single = PhysicalBinding::from_input(input.code, None, input.modifiers);
        let pair = peer.as_deref().and_then(|other| {
            PhysicalBinding::from_input(input.code, Some(other), input.modifiers)
        });
        let mask = bit(input.down, 0)
            | bit(input.repeat, 1)
            | bit(input.modifier, 2)
            | bit(already, 3)
            | bit(single.as_ref().is_some_and(&matches), 4)
            | bit(pair.as_ref().is_some_and(matches), 5);
        let role = match self.consumed.get(input.code) {
            None => 0,
            Some(Role::Press) => 1,
            Some(Role::Repeat) => 2,
        };
        let step = STEPS[usize::from(DECISION[(mask * 3 + peers.min(2)) * 3 + role])];
        if !step.keep_peers {
            self.held.clear();
        }
        if step.held {
            if !self.held.contains(input.code) {
                self.held.insert(input.code.to_owned());
            }
        } else {
            self.held.remove(input.code);
        }
        if step.repeat_peer {
            if let Some(code) = peer {
                self.consumed.insert(code, Role::Repeat);
            }
        }
        if let Some(role) = step.consumed {
            self.consumed.insert(input.code.to_owned(), role);
        } else {
            self.consumed.remove(input.code);
        }
        let binding = match step.dispatch {
            Dispatch::None => None,
            Dispatch::Single => single,
            Dispatch::Pair => pair,
        };
        KeyAction {
            handled: step.handled,
            binding,
        }
    }
}
fn bit(flag: bool, position: u32) -> usize {
    usize::from(flag) << position
}
