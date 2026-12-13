//! Lexical Node path operations over JavaScript UTF-16 strings.
const SLASH: u16 = b'/' as u16;
const BACK: u16 = b'\\' as u16;
const DOT: u16 = b'.' as u16;
const COLON: u16 = b':' as u16;

pub use crate::native_path_ops::Flavor;

impl Flavor {
    pub fn native() -> Self {
        Self::host()
    }

    pub fn join(self, args: &[&[u16]]) -> Vec<u16> {
        let windows = matches!(self, Self::Windows);
        let sep = if windows { BACK } else { SLASH };
        let mut parts = args.iter().copied().filter(|s| !s.is_empty());
        let Some(first) = parts.next() else {
            return vec![DOT];
        };
        let mut input = first.to_vec();
        for part in parts {
            input.push(sep);
            input.extend_from_slice(part);
        }
        if windows {
            let intentional_unc =
                first.len() >= 3 && is_sep(first[0]) && is_sep(first[1]) && !is_sep(first[2]);
            let leading = input.iter().take_while(|&&c| is_sep(c)).count();
            if !intentional_unc && leading > 1 {
                input.drain(1..leading);
            }
            // The Windows join implementation preserves colon-qualified device components.
            if input.split(|&c| c == BACK).any(|piece| {
                piece
                    .iter()
                    .position(|&c| c == COLON)
                    .is_some_and(|i| reserved(&piece[..i]))
            }) {
                for c in &mut input {
                    if *c == SLASH {
                        *c = BACK;
                    }
                }
                return input;
            }
            return win_normalize(&input);
        }
        let absolute = input[0] == SLASH;
        let mut result = normalized_tail(&input, absolute, false);
        if absolute {
            result.insert(0, SLASH);
        }
        if result.is_empty() {
            result.push(DOT);
        }
        if input.last() == Some(&SLASH) && result.as_slice() != [SLASH] {
            result.push(SLASH);
        }
        result
    }
}

fn is_sep(c: u16) -> bool {
    c == BACK || c == SLASH
}
fn drive(c: u16) -> bool {
    matches!(c, 65..=90 | 97..=122)
}

fn normalized_tail(path: &[u16], absolute: bool, windows: bool) -> Vec<u16> {
    let mut kept: Vec<&[u16]> = Vec::new();
    for part in path.split(|&c| c == SLASH || windows && c == BACK) {
        if part.is_empty() || part == [DOT] {
            continue;
        }
        if part == [DOT, DOT] {
            if kept.last().is_some_and(|p| *p != [DOT, DOT]) {
                kept.pop();
                continue;
            }
            if absolute {
                continue;
            }
        }
        kept.push(part);
    }
    kept.join(&(if windows { BACK } else { SLASH }))
}

fn reserved(prefix: &[u16]) -> bool {
    // JS uppercasing of these exact device names has only ASCII letters in its
    // preimage, except the superscript digits present in the names themselves.
    fn upper(c: u16) -> u16 {
        if (97..=122).contains(&c) {
            c - 32
        } else {
            c
        }
    }
    if !(3..=4).contains(&prefix.len()) {
        return false;
    }
    let first = [upper(prefix[0]), upper(prefix[1]), upper(prefix[2])];
    if prefix.len() == 3 {
        return matches!(
            first,
            [67, 79, 78] | [80, 82, 78] | [65, 85, 88] | [78, 85, 76]
        );
    }
    matches!(first, [67, 79, 77] | [76, 80, 84]) && matches!(prefix[3], 49..=57 | 185 | 178 | 179)
}

fn win_normalize(path: &[u16]) -> Vec<u16> {
    let len = path.len();
    if len == 1 {
        return vec![if path[0] == SLASH { BACK } else { path[0] }];
    }
    let colon = path.iter().position(|&c| c == COLON);
    let mut device = Vec::new();
    let mut root = 0;
    let mut absolute = is_sep(path[0]);
    if absolute {
        if !is_sep(path[1]) {
            root = 1;
        } else {
            let server_end = 2 + path[2..].iter().take_while(|&&c| !is_sep(c)).count();
            let share = server_end
                + path[server_end..]
                    .iter()
                    .take_while(|&&c| is_sep(c))
                    .count();
            if server_end > 2 && share < len {
                let share_end = share + path[share..].iter().take_while(|&&c| !is_sep(c)).count();
                let server = &path[2..server_end];
                device.extend_from_slice(&[BACK, BACK]);
                device.extend_from_slice(server);
                if server == [DOT] || server == [63] {
                    root = 4;
                    if let Some(i) = colon.filter(|&i| i >= 4 && reserved(&path[4..i])) {
                        device = vec![BACK, BACK, 63, BACK];
                        device.extend_from_slice(&path[4..=i]);
                        root = i + 1;
                    }
                } else {
                    device.push(BACK);
                    device.extend_from_slice(&path[share..share_end]);
                    if share_end == len {
                        device.push(BACK);
                        return device;
                    }
                    root = share_end;
                }
            }
        }
    } else if let Some(i) = colon {
        if i == 1 && drive(path[0]) {
            device.extend_from_slice(&path[..2]);
            root = 2;
            if len > 2 && is_sep(path[2]) {
                absolute = true;
                root = 3;
            }
        } else if reserved(&path[..i]) {
            device.extend_from_slice(&path[..=i]);
            root = i + 1;
        }
    }
    let mut tail = normalized_tail(&path[root..], absolute, true);
    if tail.is_empty() && !absolute {
        tail.push(DOT);
    }
    if !tail.is_empty() && is_sep(path[len - 1]) {
        tail.push(BACK);
    }
    let relative_colon = !absolute
        && device.is_empty()
        && colon.is_some()
        && (tail.len() >= 2 && drive(tail[0]) && tail[1] == COLON
            || path
                .iter()
                .enumerate()
                .any(|(i, &c)| c == COLON && (i + 1 == len || is_sep(path[i + 1]))));
    // String.slice(0, -1) is used by the reference when the colon is absent.
    let mut result = if relative_colon || reserved(&path[..colon.unwrap_or(len - 1)]) {
        vec![DOT, BACK]
    } else {
        Vec::new()
    };
    result.extend(device);
    if absolute {
        result.push(BACK);
    }
    result.extend(tail);
    result
}

pub mod generated;
