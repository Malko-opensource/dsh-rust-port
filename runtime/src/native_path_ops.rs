//! Node's lexical path operations over JavaScript UTF-16 strings.
use crate::wire::WireText;

#[derive(Clone, Copy)]
pub enum Flavor {
    Windows,
    Posix,
}
impl Flavor {
    pub const fn host() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else {
            Self::Posix
        }
    }
    fn sep(self, u: u16) -> bool {
        u == 47 || matches!(self, Self::Windows) && u == 92
    }
    fn drive(self, path: &[u16]) -> bool {
        matches!(self, Self::Windows)
            && path.len() >= 2
            && path[1] == 58
            && matches!(path[0],65..=90|97..=122)
    }
}
pub fn is_absolute(flavor: Flavor, path: &WireText) -> bool {
    let p = &path.0;
    p.first().is_some_and(|u| flavor.sep(*u))
        || flavor.drive(p) && p.get(2).is_some_and(|u| flavor.sep(*u))
}

pub fn dirname(flavor: Flavor, path: &WireText) -> WireText {
    let p = &path.0;
    let dot = || WireText(vec![46]);
    if p.is_empty() {
        return dot();
    }
    if matches!(flavor, Flavor::Posix) {
        let slash = p[0] == 47;
        let end = p
            .iter()
            .rposition(|u| *u != 47)
            .and_then(|i| p[..i].iter().rposition(|u| *u == 47));
        return match end {
            Some(1) if slash => WireText(vec![47, 47]),
            Some(i) if i > 0 => WireText(p[..i].to_vec()),
            _ if slash => WireText(vec![47]),
            _ => dot(),
        };
    }
    let mut root = 0;
    if flavor.sep(p[0]) {
        root = 1;
        if p.get(1).is_some_and(|u| flavor.sep(*u)) {
            let mut i = 2;
            while i < p.len() && !flavor.sep(p[i]) {
                i += 1;
            }
            if i > 2 && i < p.len() {
                while i < p.len() && flavor.sep(p[i]) {
                    i += 1;
                }
                let share = i;
                while i < p.len() && !flavor.sep(p[i]) {
                    i += 1;
                }
                if i > share {
                    if i == p.len() {
                        return path.clone();
                    }
                    root = i + 1;
                }
            }
        }
    } else if flavor.drive(p) {
        root = if p.get(2).is_some_and(|u| flavor.sep(*u)) {
            3
        } else {
            2
        };
    }
    let split = p[root..]
        .iter()
        .rposition(|u| !flavor.sep(*u))
        .and_then(|i| p[root..root + i].iter().rposition(|u| flavor.sep(*u)));
    match split {
        Some(i) => WireText(p[..root + i].to_vec()),
        None if root > 0 => WireText(p[..root].to_vec()),
        None => dot(),
    }
}

fn component(flavor: Flavor, p: &[u16]) -> (usize, usize) {
    let start = if flavor.drive(p) { 2 } else { 0 };
    let Some(end) = p[start..]
        .iter()
        .rposition(|u| !flavor.sep(*u))
        .map(|i| start + i + 1)
    else {
        return (start, start);
    };
    let begin = p[start..end]
        .iter()
        .rposition(|u| flavor.sep(*u))
        .map_or(start, |i| start + i + 1);
    (begin, end)
}

pub fn basename(flavor: Flavor, path: &WireText, suffix: Option<&WireText>) -> WireText {
    let p = &path.0;
    let (start, end) = component(flavor, p);
    let Some(s) = suffix
        .map(|s| s.0.as_slice())
        .filter(|s| !s.is_empty() && s.len() <= p.len())
    else {
        return WireText(p[start..end].to_vec());
    };
    if s == p {
        return WireText(vec![]);
    }
    let name = &p[start..end];
    // Node's explicit-suffix branch retains trailing separators when every
    // character tested matched, but the suffix was longer than the component.
    let len = if s.len() > name.len() && s.ends_with(name) {
        p.len() - start
    } else if s.len() < name.len() && name.ends_with(s) {
        name.len() - s.len()
    } else {
        name.len()
    };
    WireText(p[start..start + len].to_vec())
}

pub fn extname(flavor: Flavor, path: &WireText) -> WireText {
    let (start, end) = component(flavor, &path.0);
    let last = &path.0[start..end];
    match last.iter().rposition(|u| *u == 46) {
        Some(i) if i > 0 && last != [46, 46] => WireText(last[i..].to_vec()),
        _ => WireText(vec![]),
    }
}
