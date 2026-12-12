//! Interim: `plugins::fs::schema` (argument parsing and validation shared
//! with the fs tools) by path until `plugins::fs` is registered; then use
//! `crate::plugins::fs::schema`. Its `FsError` conversion is satisfied by
//! an uninhabited stand-in and its `local::js_trim` by the same one-liner.
#![allow(dead_code)]

pub mod service {
    pub enum Never {}
    impl Never {
        pub fn as_str(&self) -> &'static str {
            match *self {}
        }
    }
    pub struct Foreign {
        pub name: &'static str,
        pub code: String,
    }
    pub struct FsError {
        pub message: String,
        pub code: Never,
        pub foreign: Option<Foreign>,
    }
}

/// `plugins::fs::local::js_trim`, the one item `schema` takes from there.
pub mod local {
    pub fn js_trim(text: &str) -> &str {
        text.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{FEFF}')
    }
}

#[path = "../fs/schema.rs"]
pub mod schema;
