// Generated from workspace changes, path descent and the original descent examples.
use crate::wire::WireText;
use serde::Serialize;

pub(super) const OBSERVED: &str = "fs/observed";
pub(super) const OUTSIDE: &str = "Directory is outside the workspace";

#[derive(Debug, Serialize)]
#[serde(tag = "kind")]
pub enum WatchFrame {
    #[serde(rename = "ready")]
    Ready,
    #[serde(rename = "change")]
    Change { change: Change },
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Change {
    Present {
        #[serde(rename = "absolutePath")]
        absolute_path: WireText,
        version: WireText,
    },
    Absent {
        #[serde(rename = "absolutePath")]
        absolute_path: WireText,
        absent: bool,
    },
}

#[rustfmt::skip]
pub(super) fn descent(root: &[u16], directory: &[u16]) -> Option<Vec<u16>> {
    let posix = root.first() == Some(&47);
    let slash = |unit: u16| unit == 47 || unit == 92;
    let drive = root.len() >= 3
        && root[0] <= 127
        && (root[0] as u8).is_ascii_alphabetic()
        && root[1] == 58
        && slash(root[2]);
    if !posix && !root.first().is_some_and(|&u| slash(u)) && !drive {
        return None;
    }
    let separator = if posix { 47 } else { 92 };
    let end = root.iter().rposition(|&c| c != separator).map_or(0, |i| i + 1);
    let suffix = directory.strip_prefix(&root[..end])?;
    if !suffix.is_empty() && suffix[0] != separator {
        return None;
    }
    let mut path = Vec::new();
    for name in suffix.split(|&c| c == 47 || !posix && c == 92) {
        if name.is_empty() || name == [46] { continue; }
        if name == [46, 46] { return None; }
        if !path.is_empty() { path.push(47); }
        path.extend_from_slice(name);
    }
    Some(path)
}

#[test]
#[rustfmt::skip]
fn pinned_workspace_descent_examples() {
    for (root, directory, expected) in [
        ("/work/app", "/work/app", Some("")),
        ("/work/app/", "/work/app/src", Some("src")),
        ("/work/app", "/work/app/src/lib", Some("src/lib")),
        ("/", "/etc", Some("etc")),
        ("/work/app", "/work/app//src/./lib", Some("src/lib")),
        ("/work/app", "/work/app/link/..", None),
        ("/work/app", "/work/app/link/../src", None),
        ("/work/app", "/work/app/src/..hidden", Some("src/..hidden")),
        ("/ws/../ws/./sub", "/ws/../ws/./sub/link/nested", Some("link/nested")),
        ("/ws/../ws/./sub", "/ws/sub/link", None),
        ("/work/app", "/work", None),
        ("/work/app", "/work/other", None),
        ("/work/app", "/work/app-two", None),
        ("/work/app", "/home/user", None),
        ("C:\\Work\\App", "C:\\Work\\App", Some("")),
        ("C:\\Work\\App", "C:\\Work\\App\\src\\lib", Some("src/lib")),
        ("C:\\", "C:\\Users", Some("Users")),
        ("\\\\server\\share\\app", "\\\\server\\share\\app\\src", Some("src")),
        ("C:\\Work\\App", "C:\\Work\\App\\link\\..\\src", None),
        ("C:\\Work\\App", "c:\\work\\app\\src", None),
        ("C:\\Work\\App", "C:\\Work", None),
        ("C:\\Work\\App", "D:\\Work\\App\\src", None),
        ("\\\\server\\share\\workspace", "C:\\outside", None),
        ("//server/share/workspace", "C:\\outside", None),
        ("//tmp/x", "/etc", None),
        ("work/app", "work/app/src", None),
        ("ssh://host/work/app", "ssh://host/work/app/src", None),
        ("/work/app", "/work/app/src\\..\\lib", Some("src\\..\\lib")),
    ] {
        let units = |s: &str| s.encode_utf16().collect::<Vec<_>>();
        assert_eq!(descent(&units(root), &units(directory)), expected.map(units), "{root}, {directory}");
    }
}
