//! The picomatch subset the packer's tables and npm `files` lists use, with
//! `{ dot: true }`: `/`-separated segments, `**` for zero or more segments
//! (so `a/**` also matches `a`), `*` for any run inside one segment (empty
//! included) and `?` for one character. Braces, extglobs and character
//! classes are not supported and match literally.

/// A compiled list of globs; a path matches when any glob does.
#[derive(Clone, Debug)]
pub struct GlobSet {
    patterns: Vec<Vec<String>>,
}

impl GlobSet {
    pub fn new<S: AsRef<str>>(patterns: &[S]) -> Self {
        Self {
            patterns: patterns
                .iter()
                .map(|p| p.as_ref().split('/').map(str::to_owned).collect())
                .collect(),
        }
    }

    pub fn is_match(&self, path: &str) -> bool {
        let segments: Vec<&str> = path.split('/').collect();
        self.patterns
            .iter()
            .any(|pattern| match_segments(pattern, &segments))
    }
}

fn match_segments(pattern: &[String], path: &[&str]) -> bool {
    match pattern.split_first() {
        None => path.is_empty(),
        Some((head, rest)) if head == "**" => {
            (0..=path.len()).any(|skip| match_segments(rest, &path[skip..]))
        }
        Some((head, rest)) => match path.split_first() {
            Some((segment, tail)) => {
                match_segment(head.as_bytes(), segment.as_bytes()) && match_segments(rest, tail)
            }
            None => false,
        },
    }
}

fn match_segment(pattern: &[u8], text: &[u8]) -> bool {
    match pattern.split_first() {
        None => text.is_empty(),
        Some((b'*', rest)) => (0..=text.len()).any(|skip| match_segment(rest, &text[skip..])),
        Some((b'?', rest)) => {
            // One character, not one byte.
            let width = text.first().map_or(0, |&b| {
                if b < 0x80 {
                    1
                } else if b >= 0xf0 {
                    4
                } else if b >= 0xe0 {
                    3
                } else {
                    2
                }
            });
            width > 0 && width <= text.len() && match_segment(rest, &text[width..])
        }
        Some((&c, rest)) => text.first() == Some(&c) && match_segment(rest, &text[1..]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experimental::webworker_packer::rules::{EXCLUDE, PAGE_ASSETS};

    // Expectations recorded from picomatch 4 with { dot: true } in the checks copy.
    #[test]
    fn matches_like_picomatch() {
        let excluded = GlobSet::new(EXCLUDE);
        for (path, expected) in [
            ("tests", true),
            ("tests/a", true),
            ("a/tests/b", false),
            (".map", true),
            ("a/.b.map", true),
            ("x.map", true),
            ("a/b/c.d.ts", true),
            ("a.d.ts", true),
        ] {
            assert_eq!(excluded.is_match(path), expected, "{path}");
        }
        let page = GlobSet::new(PAGE_ASSETS);
        for (path, expected) in [
            ("node_modules/a/lib/client.js", true),
            ("node_modules/@s/a/lib/client.x.js", true),
            ("node_modules/@s/lib/client.js", true),
            ("node_modules/a/lib/client..js", true),
            ("node_modules/.a/lib/client.js", true),
            ("node_modules/a/lib/client.a/b.js", false),
            ("node_modules/@s/lib/client.x.js", true),
        ] {
            assert_eq!(page.is_match(path), expected, "{path}");
        }
        let lib = GlobSet::new(&["lib", "lib/**"]);
        for (path, expected) in [
            ("lib", true),
            ("lib/a", true),
            ("lib/.x/y", true),
            ("libx", false),
        ] {
            assert_eq!(lib.is_match(path), expected, "{path}");
        }
    }
}
