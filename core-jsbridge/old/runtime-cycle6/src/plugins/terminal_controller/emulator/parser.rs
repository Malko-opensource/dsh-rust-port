//! The parts of @xterm/headless 6.0.0's `EscapeSequenceParser` that are data (src/common/parser/
//! EscapeSequenceParser.ts, Params.ts, OscParser.ts, Constants.ts): the VT500 transition table, CSI parameters and
//! the OSC sub-parser. The dispatch loop lives with the handlers in `input.rs`.
use std::sync::LazyLock;

pub const GROUND: u8 = 0;
pub const ESCAPE: u8 = 1;
const ESCAPE_INTERMEDIATE: u8 = 2;
const CSI_ENTRY: u8 = 3;
const CSI_PARAM: u8 = 4;
const CSI_INTERMEDIATE: u8 = 5;
const CSI_IGNORE: u8 = 6;
const SOS_PM_APC_STRING: u8 = 7;
const OSC_STRING: u8 = 8;
const DCS_ENTRY: u8 = 9;
const DCS_PARAM: u8 = 10;
const DCS_IGNORE: u8 = 11;
const DCS_INTERMEDIATE: u8 = 12;
const DCS_PASSTHROUGH: u8 = 13;

pub const IGNORE: u8 = 0;
pub const ERROR: u8 = 1;
pub const PRINT: u8 = 2;
pub const EXECUTE: u8 = 3;
pub const OSC_START: u8 = 4;
pub const OSC_PUT: u8 = 5;
pub const OSC_END: u8 = 6;
pub const CSI_DISPATCH: u8 = 7;
pub const PARAM: u8 = 8;
pub const COLLECT: u8 = 9;
pub const ESC_DISPATCH: u8 = 10;
pub const CLEAR: u8 = 11;
pub const DCS_HOOK: u8 = 12;
pub const DCS_PUT: u8 = 13;
pub const DCS_UNHOOK: u8 = 14;

pub const NON_ASCII_PRINTABLE: u32 = 0xA0;

struct Table(Vec<u8>);

impl Table {
    fn add(&mut self, code: u32, state: u8, action: u8, next: u8) {
        self.0[(usize::from(state) << 8) | code as usize] = (action << 4) | next;
    }
    fn add_many(&mut self, codes: &[u32], state: u8, action: u8, next: u8) {
        for &code in codes {
            self.add(code, state, action, next);
        }
    }
}

fn r(start: u32, end: u32) -> Vec<u32> {
    (start..end).collect()
}

/// `VT500_TRANSITION_TABLE`: entries are `action << 4 | next state`.
pub static TRANSITIONS: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let mut t = Table(vec![(ERROR << 4) | GROUND; 4095]);
    let printables = r(0x20, 0x7f);
    let mut executables = r(0x00, 0x18);
    executables.push(0x19);
    executables.extend(r(0x1c, 0x20));
    t.add_many(&printables, GROUND, PRINT, GROUND);
    for state in GROUND..=DCS_PASSTHROUGH {
        t.add_many(&[0x18, 0x1a, 0x99, 0x9a], state, EXECUTE, GROUND);
        t.add_many(&r(0x80, 0x90), state, EXECUTE, GROUND);
        t.add_many(&r(0x90, 0x98), state, EXECUTE, GROUND);
        t.add(0x9c, state, IGNORE, GROUND);
        t.add(0x1b, state, CLEAR, ESCAPE);
        t.add(0x9d, state, OSC_START, OSC_STRING);
        t.add_many(&[0x98, 0x9e, 0x9f], state, IGNORE, SOS_PM_APC_STRING);
        t.add(0x9b, state, CLEAR, CSI_ENTRY);
        t.add(0x90, state, CLEAR, DCS_ENTRY);
    }
    t.add_many(&executables, GROUND, EXECUTE, GROUND);
    t.add_many(&executables, ESCAPE, EXECUTE, ESCAPE);
    t.add(0x7f, ESCAPE, IGNORE, ESCAPE);
    t.add_many(&executables, OSC_STRING, IGNORE, OSC_STRING);
    t.add_many(&executables, CSI_ENTRY, EXECUTE, CSI_ENTRY);
    t.add(0x7f, CSI_ENTRY, IGNORE, CSI_ENTRY);
    t.add_many(&executables, CSI_PARAM, EXECUTE, CSI_PARAM);
    t.add(0x7f, CSI_PARAM, IGNORE, CSI_PARAM);
    t.add_many(&executables, CSI_IGNORE, EXECUTE, CSI_IGNORE);
    t.add_many(&executables, CSI_INTERMEDIATE, EXECUTE, CSI_INTERMEDIATE);
    t.add(0x7f, CSI_INTERMEDIATE, IGNORE, CSI_INTERMEDIATE);
    t.add_many(
        &executables,
        ESCAPE_INTERMEDIATE,
        EXECUTE,
        ESCAPE_INTERMEDIATE,
    );
    t.add(0x7f, ESCAPE_INTERMEDIATE, IGNORE, ESCAPE_INTERMEDIATE);
    t.add(0x5d, ESCAPE, OSC_START, OSC_STRING);
    t.add_many(&printables, OSC_STRING, OSC_PUT, OSC_STRING);
    t.add(0x7f, OSC_STRING, OSC_PUT, OSC_STRING);
    t.add_many(&[0x9c, 0x1b, 0x18, 0x1a, 0x07], OSC_STRING, OSC_END, GROUND);
    t.add_many(&r(0x1c, 0x20), OSC_STRING, IGNORE, OSC_STRING);
    t.add_many(&[0x58, 0x5e, 0x5f], ESCAPE, IGNORE, SOS_PM_APC_STRING);
    t.add_many(&printables, SOS_PM_APC_STRING, IGNORE, SOS_PM_APC_STRING);
    t.add_many(&executables, SOS_PM_APC_STRING, IGNORE, SOS_PM_APC_STRING);
    t.add(0x9c, SOS_PM_APC_STRING, IGNORE, GROUND);
    t.add(0x7f, SOS_PM_APC_STRING, IGNORE, SOS_PM_APC_STRING);
    t.add(0x5b, ESCAPE, CLEAR, CSI_ENTRY);
    t.add_many(&r(0x40, 0x7f), CSI_ENTRY, CSI_DISPATCH, GROUND);
    t.add_many(&r(0x30, 0x3c), CSI_ENTRY, PARAM, CSI_PARAM);
    t.add_many(&[0x3c, 0x3d, 0x3e, 0x3f], CSI_ENTRY, COLLECT, CSI_PARAM);
    t.add_many(&r(0x30, 0x3c), CSI_PARAM, PARAM, CSI_PARAM);
    t.add_many(&r(0x40, 0x7f), CSI_PARAM, CSI_DISPATCH, GROUND);
    t.add_many(&[0x3c, 0x3d, 0x3e, 0x3f], CSI_PARAM, IGNORE, CSI_IGNORE);
    t.add_many(&r(0x20, 0x40), CSI_IGNORE, IGNORE, CSI_IGNORE);
    t.add(0x7f, CSI_IGNORE, IGNORE, CSI_IGNORE);
    t.add_many(&r(0x40, 0x7f), CSI_IGNORE, IGNORE, GROUND);
    t.add_many(&r(0x20, 0x30), CSI_ENTRY, COLLECT, CSI_INTERMEDIATE);
    t.add_many(&r(0x20, 0x30), CSI_INTERMEDIATE, COLLECT, CSI_INTERMEDIATE);
    t.add_many(&r(0x30, 0x40), CSI_INTERMEDIATE, IGNORE, CSI_IGNORE);
    t.add_many(&r(0x40, 0x7f), CSI_INTERMEDIATE, CSI_DISPATCH, GROUND);
    t.add_many(&r(0x20, 0x30), CSI_PARAM, COLLECT, CSI_INTERMEDIATE);
    t.add_many(&r(0x20, 0x30), ESCAPE, COLLECT, ESCAPE_INTERMEDIATE);
    t.add_many(
        &r(0x20, 0x30),
        ESCAPE_INTERMEDIATE,
        COLLECT,
        ESCAPE_INTERMEDIATE,
    );
    t.add_many(&r(0x30, 0x7f), ESCAPE_INTERMEDIATE, ESC_DISPATCH, GROUND);
    t.add_many(&r(0x30, 0x50), ESCAPE, ESC_DISPATCH, GROUND);
    t.add_many(&r(0x51, 0x58), ESCAPE, ESC_DISPATCH, GROUND);
    t.add_many(&[0x59, 0x5a, 0x5c], ESCAPE, ESC_DISPATCH, GROUND);
    t.add_many(&r(0x60, 0x7f), ESCAPE, ESC_DISPATCH, GROUND);
    t.add(0x50, ESCAPE, CLEAR, DCS_ENTRY);
    t.add_many(&executables, DCS_ENTRY, IGNORE, DCS_ENTRY);
    t.add(0x7f, DCS_ENTRY, IGNORE, DCS_ENTRY);
    t.add_many(&r(0x1c, 0x20), DCS_ENTRY, IGNORE, DCS_ENTRY);
    t.add_many(&r(0x20, 0x30), DCS_ENTRY, COLLECT, DCS_INTERMEDIATE);
    t.add_many(&r(0x30, 0x3c), DCS_ENTRY, PARAM, DCS_PARAM);
    t.add_many(&[0x3c, 0x3d, 0x3e, 0x3f], DCS_ENTRY, COLLECT, DCS_PARAM);
    t.add_many(&executables, DCS_IGNORE, IGNORE, DCS_IGNORE);
    t.add_many(&r(0x20, 0x80), DCS_IGNORE, IGNORE, DCS_IGNORE);
    t.add_many(&r(0x1c, 0x20), DCS_IGNORE, IGNORE, DCS_IGNORE);
    t.add_many(&executables, DCS_PARAM, IGNORE, DCS_PARAM);
    t.add(0x7f, DCS_PARAM, IGNORE, DCS_PARAM);
    t.add_many(&r(0x1c, 0x20), DCS_PARAM, IGNORE, DCS_PARAM);
    t.add_many(&r(0x30, 0x3c), DCS_PARAM, PARAM, DCS_PARAM);
    t.add_many(&[0x3c, 0x3d, 0x3e, 0x3f], DCS_PARAM, IGNORE, DCS_IGNORE);
    t.add_many(&r(0x20, 0x30), DCS_PARAM, COLLECT, DCS_INTERMEDIATE);
    t.add_many(&executables, DCS_INTERMEDIATE, IGNORE, DCS_INTERMEDIATE);
    t.add(0x7f, DCS_INTERMEDIATE, IGNORE, DCS_INTERMEDIATE);
    t.add_many(&r(0x1c, 0x20), DCS_INTERMEDIATE, IGNORE, DCS_INTERMEDIATE);
    t.add_many(&r(0x20, 0x30), DCS_INTERMEDIATE, COLLECT, DCS_INTERMEDIATE);
    t.add_many(&r(0x30, 0x40), DCS_INTERMEDIATE, IGNORE, DCS_IGNORE);
    t.add_many(&r(0x40, 0x7f), DCS_INTERMEDIATE, DCS_HOOK, DCS_PASSTHROUGH);
    t.add_many(&r(0x40, 0x7f), DCS_PARAM, DCS_HOOK, DCS_PASSTHROUGH);
    t.add_many(&r(0x40, 0x7f), DCS_ENTRY, DCS_HOOK, DCS_PASSTHROUGH);
    t.add_many(&executables, DCS_PASSTHROUGH, DCS_PUT, DCS_PASSTHROUGH);
    t.add_many(&printables, DCS_PASSTHROUGH, DCS_PUT, DCS_PASSTHROUGH);
    t.add(0x7f, DCS_PASSTHROUGH, IGNORE, DCS_PASSTHROUGH);
    t.add_many(
        &[0x1b, 0x9c, 0x18, 0x1a],
        DCS_PASSTHROUGH,
        DCS_UNHOOK,
        GROUND,
    );
    t.add(NON_ASCII_PRINTABLE, GROUND, PRINT, GROUND);
    t.add(NON_ASCII_PRINTABLE, OSC_STRING, OSC_PUT, OSC_STRING);
    t.add(NON_ASCII_PRINTABLE, CSI_IGNORE, IGNORE, CSI_IGNORE);
    t.add(NON_ASCII_PRINTABLE, DCS_IGNORE, IGNORE, DCS_IGNORE);
    t.add(
        NON_ASCII_PRINTABLE,
        DCS_PASSTHROUGH,
        DCS_PUT,
        DCS_PASSTHROUGH,
    );
    t.0
});

const MAX_VALUE: i32 = 0x7FFF_FFFF;
const MAX_LENGTH: usize = 32;
const MAX_SUB_PARAMS: usize = 32;

/// `Params` (32 parameters, 32 sub-parameters). Slots past `length` keep earlier values, as the typed arrays do.
#[derive(Clone, Debug)]
pub struct Params {
    pub params: [i32; MAX_LENGTH],
    pub length: usize,
    sub_params: [i32; MAX_SUB_PARAMS],
    sub_length: usize,
    sub_index: [u16; MAX_LENGTH],
    reject_digits: bool,
    reject_sub_digits: bool,
    digit_is_sub: bool,
}

impl Default for Params {
    fn default() -> Params {
        Params {
            params: [0; MAX_LENGTH],
            length: 0,
            sub_params: [0; MAX_SUB_PARAMS],
            sub_length: 0,
            sub_index: [0; MAX_LENGTH],
            reject_digits: false,
            reject_sub_digits: false,
            digit_is_sub: false,
        }
    }
}

impl Params {
    pub fn reset(&mut self) {
        self.length = 0;
        self.sub_length = 0;
        self.reject_digits = false;
        self.reject_sub_digits = false;
        self.digit_is_sub = false;
    }

    pub fn add_param(&mut self, value: i32) {
        self.digit_is_sub = false;
        if self.length >= MAX_LENGTH {
            self.reject_digits = true;
            return;
        }
        self.sub_index[self.length] = ((self.sub_length << 8) | self.sub_length) as u16;
        self.params[self.length] = value.min(MAX_VALUE);
        self.length += 1;
    }

    pub fn add_sub_param(&mut self, value: i32) {
        self.digit_is_sub = true;
        if self.length == 0 {
            return;
        }
        if self.reject_digits || self.sub_length >= MAX_SUB_PARAMS {
            self.reject_sub_digits = true;
            return;
        }
        self.sub_params[self.sub_length] = value.min(MAX_VALUE);
        self.sub_length += 1;
        self.sub_index[self.length - 1] = self.sub_index[self.length - 1].wrapping_add(1);
    }

    pub fn add_digit(&mut self, value: i32) {
        let length = if self.digit_is_sub {
            self.sub_length
        } else {
            self.length
        };
        if self.reject_digits || length == 0 || (self.digit_is_sub && self.reject_sub_digits) {
            return;
        }
        let store = if self.digit_is_sub {
            &mut self.sub_params
        } else {
            &mut self.params
        };
        let current = store[length - 1];
        store[length - 1] = if current != -1 {
            (i64::from(current) * 10 + i64::from(value)).min(i64::from(MAX_VALUE)) as i32
        } else {
            value
        };
    }

    pub fn has_sub_params(&self, index: usize) -> bool {
        let packed = self.sub_index.get(index).copied().unwrap_or(0);
        (packed & 0xFF) as i32 - (packed >> 8) as i32 > 0
    }

    pub fn sub_params(&self, index: usize) -> &[i32] {
        let packed = self.sub_index.get(index).copied().unwrap_or(0);
        let start = usize::from(packed >> 8);
        let end = usize::from(packed & 0xFF);
        if end > start {
            &self.sub_params[start..end.min(MAX_SUB_PARAMS)]
        } else {
            &[]
        }
    }

    /// `params.params[index]`, stale slots included.
    pub fn at(&self, index: usize) -> i64 {
        self.params.get(index).copied().map_or(0, i64::from)
    }

    /// `params.params[index] || 1`.
    pub fn or_one(&self, index: usize) -> i64 {
        match self.at(index) {
            0 => 1,
            value => value,
        }
    }
}

const PAYLOAD_LIMIT: usize = 10_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OscState {
    Start,
    Id,
    Payload,
    Abort,
}

/// `OscParser` with the identifiers the input handler registers; the payload is kept for those only.
#[derive(Clone, Debug)]
pub struct OscParser {
    state: OscState,
    id: i64,
    active: bool,
    data: Vec<u16>,
    hit_limit: bool,
}

impl Default for OscParser {
    fn default() -> OscParser {
        OscParser {
            state: OscState::Start,
            id: -1,
            active: false,
            data: Vec::new(),
            hit_limit: false,
        }
    }
}

const HANDLED: &[i64] = &[0, 1, 2, 4, 8, 10, 11, 12, 104, 110, 111, 112];

impl OscParser {
    pub fn reset(&mut self) {
        self.state = OscState::Start;
        self.id = -1;
        self.active = false;
    }

    pub fn start(&mut self) {
        self.reset();
        self.state = OscState::Id;
    }

    fn begin_payload(&mut self) {
        self.active = HANDLED.contains(&self.id);
        if self.active {
            self.data.clear();
            self.hit_limit = false;
        }
    }

    fn append(&mut self, codes: &[u32]) {
        if !self.active || self.hit_limit {
            return;
        }
        for &code in codes {
            push_utf16(&mut self.data, code);
        }
        if self.data.len() > PAYLOAD_LIMIT {
            self.data.clear();
            self.hit_limit = true;
        }
    }

    pub fn put(&mut self, codes: &[u32]) {
        if self.state == OscState::Abort {
            return;
        }
        let mut start = 0;
        if self.state == OscState::Id {
            while start < codes.len() {
                let code = codes[start];
                start += 1;
                if code == 0x3b {
                    self.state = OscState::Payload;
                    self.begin_payload();
                    break;
                }
                if !(0x30..=0x39).contains(&code) {
                    self.state = OscState::Abort;
                    return;
                }
                if self.id == -1 {
                    self.id = 0;
                }
                self.id = self
                    .id
                    .saturating_mul(10)
                    .saturating_add(i64::from(code) - 48);
            }
        }
        if self.state == OscState::Payload && start < codes.len() {
            self.append(&codes[start..]);
        }
    }

    /// `end`: the identifier and payload for a handler to run, if any.
    pub fn end(&mut self, success: bool) -> Option<(i64, Vec<u16>)> {
        if self.state == OscState::Start {
            return None;
        }
        let mut dispatch = None;
        if self.state != OscState::Abort {
            if self.state == OscState::Id {
                self.begin_payload();
            }
            if self.active {
                if !self.hit_limit && success {
                    dispatch = Some((self.id, std::mem::take(&mut self.data)));
                }
                self.data.clear();
                self.hit_limit = false;
            }
        }
        self.reset();
        dispatch
    }
}

/// `String.fromCharCode` of a decoded code point into UTF-16 units.
pub fn push_utf16(out: &mut Vec<u16>, code: u32) {
    if code > 0xFFFF {
        let value = code - 0x10000;
        out.push(((value >> 10) + 0xD800) as u16);
        out.push(((value % 0x400) + 0xDC00) as u16);
    } else {
        out.push(code as u16);
    }
}

/// `StringToUtf32`: pairs surrogates (also across writes), keeps unpaired ones, and drops U+FEFF.
#[derive(Clone, Debug, Default)]
pub struct StringToUtf32 {
    interim: u16,
}

impl StringToUtf32 {
    pub fn decode(&mut self, input: &[u16], target: &mut Vec<u32>) {
        target.clear();
        if input.is_empty() {
            return;
        }
        let mut start = 0;
        if self.interim != 0 {
            let second = input[0];
            start = 1;
            if (0xDC00..=0xDFFF).contains(&second) {
                target.push(
                    (u32::from(self.interim) - 0xD800) * 0x400 + u32::from(second) - 0xDC00
                        + 0x10000,
                );
            } else {
                target.push(u32::from(self.interim));
                target.push(u32::from(second));
            }
            self.interim = 0;
        }
        let mut i = start;
        while i < input.len() {
            let code = input[i];
            if (0xD800..=0xDBFF).contains(&code) {
                i += 1;
                if i >= input.len() {
                    self.interim = code;
                    return;
                }
                let second = input[i];
                if (0xDC00..=0xDFFF).contains(&second) {
                    target.push(
                        (u32::from(code) - 0xD800) * 0x400 + u32::from(second) - 0xDC00 + 0x10000,
                    );
                } else {
                    target.push(u32::from(code));
                    target.push(u32::from(second));
                }
                i += 1;
                continue;
            }
            if code != 0xFEFF {
                target.push(u32::from(code));
            }
            i += 1;
        }
    }
}
