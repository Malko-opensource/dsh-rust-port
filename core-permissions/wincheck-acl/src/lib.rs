//! Windows type-check harness for plugins::permissions::windows_acl (and the
//! cfg(windows) block of sandbox_local). Host types are stubs; the
//! permissions helpers and the sandbox_local block are verbatim copies.
#![allow(dead_code, unused_imports)]
pub mod plugin_host {
    use std::sync::Arc;
    pub struct Context;
    pub struct Effect;
    impl Context {
        pub fn get<T>(&self, _name: &str) -> Option<Arc<T>> { None }
        pub fn effect(&self, _dispose: impl FnOnce() + Send + 'static) -> Result<Effect, String> { Ok(Effect) }
    }
    pub mod registries { pub mod skills {
        pub struct Skill { pub name: String, pub description: String, pub provider: String, pub content: String, pub resource_base: Option<serde_json::Value>, pub model_invocable: bool, pub user_invocable: bool }
        pub struct Skills;
        impl Skills { pub fn register(self: &std::sync::Arc<Self>, _ctx: &crate::plugin_host::Context, _skill: Skill) -> Result<crate::plugin_host::Effect, String> { Ok(crate::plugin_host::Effect) } }
    } }
}
/// Stub of runtime/src/mailbox.rs (same signatures used by windows_acl).
pub mod mailbox {
    pub struct Mailbox;
    pub struct MailboxLoop;
    pub fn mailbox(_name: impl Into<String>) -> (Mailbox, MailboxLoop) {
        (Mailbox, MailboxLoop)
    }
}

/// Stub of runtime/src/offthread.rs `thread` (same signature).
pub mod offthread {
    pub fn thread<F, T>(
        name: impl Into<String>,
        mailbox: crate::mailbox::Mailbox,
        f: F,
    ) -> std::io::Result<std::thread::JoinHandle<T>>
    where
        F: FnOnce(crate::mailbox::Mailbox) -> T + Send + 'static,
        T: Send + 'static,
    {
        std::thread::Builder::new().name(name.into()).spawn(move || f(mailbox))
    }
}

#[path = "."] // nested #[path]s below are relative to this file's folder
pub mod plugins { #[path = "."] pub mod permissions {
/// `path.win32.isAbsolute` / `path.posix.isAbsolute`.
pub(crate) fn is_absolute_for(path: &str, windows: bool) -> bool {
    if windows {
        let bytes = path.as_bytes();
        bytes.first().is_some_and(|b| *b == b'/' || *b == b'\\')
            || (bytes.len() > 2
                && bytes[0].is_ascii_alphabetic()
                && bytes[1] == b':'
                && (bytes[2] == b'/' || bytes[2] == b'\\'))
    } else {
        path.starts_with('/')
    }
}

/// `path.win32.resolve` / `path.posix.resolve` of an absolute path. On
/// win32 the root is kept whole: a drive (`C:\`), a UNC share
/// (`\\server\share\`, which `..` never climbs out of), or a bare `\`.
pub(crate) fn lexical_resolve_for(path: &str, windows: bool) -> String {
    if !windows {
        let parts = resolve_segments(path.split('/'));
        return format!("/{}", parts.join("/"));
    }
    let normalized = path.replace('/', "\\");
    let bytes = normalized.as_bytes();
    let (root, rest) = if normalized.starts_with("\\\\") {
        let mut segments = normalized[2..].splitn(3, '\\');
        match (segments.next(), segments.next()) {
            (Some(server), Some(share)) if !server.is_empty() && !share.is_empty() => (
                format!("\\\\{server}\\{share}\\"),
                segments.next().unwrap_or_default().to_owned(),
            ),
            _ => ("\\".to_owned(), normalized.clone()),
        }
    } else if bytes.len() > 1 && bytes[1] == b':' {
        (format!("{}\\", &normalized[..2]), normalized[2..].to_owned())
    } else {
        ("\\".to_owned(), normalized.clone())
    };
    format!("{root}{}", resolve_segments(rest.split('\\')).join("\\"))
}

fn resolve_segments<'a>(segments: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let mut parts: Vec<&str> = Vec::new();
    for part in segments {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts
}


/// `String.prototype.trim`: ECMAScript white space and line terminators.
pub(crate) fn js_trim(text: &str) -> &str {
    text.trim_matches(|c: char| {
        matches!(
            c,
            '\u{9}' | '\u{a}' | '\u{b}' | '\u{c}' | '\u{d}' | ' ' | '\u{a0}' | '\u{1680}'
                | '\u{2000}'..='\u{200a}'
                | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
        )
    })
}


    pub mod sandbox {
        /// Verbatim copy of sandbox::unicode_path.
        pub(crate) fn unicode_path(raw: std::ffi::OsString, what: &str) -> std::io::Result<String> {
            raw.into_string().map_err(|raw| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("{what} is not valid Unicode: {}", raw.to_string_lossy()),
                )
            })
        }
    }

    #[path = "../../runtime/src/plugins/permissions/windows_acl/mod.rs"]
    pub mod windows_acl;

    pub mod sandbox_local_shim {
        use super::windows_acl::{self, AclError};
        pub struct ErrorCause;
        pub fn acl_cause(_error: &AclError) -> ErrorCause { ErrorCause }
        pub trait WriteGrant: Send {
            fn add(&mut self, path: &str, standing: bool) -> Result<(), ErrorCause>;
            fn dispose(&mut self) -> Result<(), ErrorCause>;
        }
        #[cfg(windows)]
        pub fn create_grant(write_sid: &str) -> Result<Box<dyn WriteGrant>, ErrorCause> {
            struct Native(windows_acl::AclWriteGrant);
            impl WriteGrant for Native {
                fn add(&mut self, path: &str, standing: bool) -> Result<(), ErrorCause> {
                    self.0.add(path, standing).map_err(|error| acl_cause(&error))
                }
                fn dispose(&mut self) -> Result<(), ErrorCause> {
                    self.0.dispose().map_err(|error| acl_cause(&error))
                }
            }
            windows_acl::AclWriteGrant::create(write_sid)
                .map(|grant| Box::new(Native(grant)) as Box<dyn WriteGrant>)
                .map_err(|error| acl_cause(&error))
        }
    }
} }
