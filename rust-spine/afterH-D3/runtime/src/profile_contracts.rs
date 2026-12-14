// Generated from pinned profile metadata and npm semver 7.8.5.
// The ISC License
//
// Copyright (c) Isaac Z. Schlueter and Contributors
//
// Permission to use, copy, modify, and/or distribute this software for any
// purpose with or without fee is hereby granted, provided that the above
// copyright notice and this permission notice appear in all copies.
//
// THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
// WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
// MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
// ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
// WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
// ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF OR
// IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
use regex::Regex;
use std::sync::LazyLock;
pub(super) const EXEMPTIONS_FILE: &str = "compatibility.json";
pub(super) const NODE_PLATFORMS: &[&str] = &["aix", "android", "darwin", "freebsd", "haiku", "linux", "openbsd", "sunos", "win32", "cygwin", "netbsd"];
pub(super) const MAX_LENGTH: usize = 256;
pub(super) const MAX_SAFE: u64 = 9007199254740991;
pub(super) static PACKAGE_NAME: LazyLock<crate::scalar_pattern::Pattern> = LazyLock::new(|| crate::scalar_pattern::Pattern::new(r"\A(?:[\x05][\x03\x09][\x01\x03\x07\x09]*[\x02]){0,1}[\x03\x09][\x01\x03\x07\x09]*\z", &[0, 45, 47, 48, 58, 64, 65, 95, 96, 97, 123], false));
pub(super) static BUILD_STRIP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?:\+([a-zA-Z0-9-]+(?:\.[a-zA-Z0-9-]+)*))"#).expect("generated BUILD_STRIP"));
pub(super) static FULL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^v?(0|[1-9][0-9]{0,256})\.(0|[1-9][0-9]{0,256})\.(0|[1-9][0-9]{0,256})(?:-((?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|0|[1-9][0-9]{0,256})(?:\.(?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|0|[1-9][0-9]{0,256}))*))?(?:\+([a-zA-Z0-9-]{1,250}(?:\.[a-zA-Z0-9-]{1,250})*))?$"#).expect("generated FULL"));
pub(super) static COMPARATOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^((?:<|>)?=?) {0,1}(v?(0|[1-9][0-9]{0,256})\.(0|[1-9][0-9]{0,256})\.(0|[1-9][0-9]{0,256})(?:-((?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|0|[1-9][0-9]{0,256})(?:\.(?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|0|[1-9][0-9]{0,256}))*))?(?:\+([a-zA-Z0-9-]{1,250}(?:\.[a-zA-Z0-9-]{1,250})*))?)$|^$"#).expect("generated COMPARATOR"));
pub(super) static XRANGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^((?:<|>)?=?) {0,1}[v= ]*(0|[1-9][0-9]{0,256}|x|X|\*)(?:\.(0|[1-9][0-9]{0,256}|x|X|\*)(?:\.(0|[1-9][0-9]{0,256}|x|X|\*)(?:(?:-((?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|0|[1-9][0-9]{0,256})(?:\.(?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|0|[1-9][0-9]{0,256}))*)))?(?:\+([a-zA-Z0-9-]{1,250}(?:\.[a-zA-Z0-9-]{1,250})*))?)?)?$"#).expect("generated XRANGE"));
pub(super) static CARET: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^(?:\^)[v= ]*(0|[1-9][0-9]{0,256}|x|X|\*)(?:\.(0|[1-9][0-9]{0,256}|x|X|\*)(?:\.(0|[1-9][0-9]{0,256}|x|X|\*)(?:(?:-((?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|0|[1-9][0-9]{0,256})(?:\.(?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|0|[1-9][0-9]{0,256}))*)))?(?:\+([a-zA-Z0-9-]{1,250}(?:\.[a-zA-Z0-9-]{1,250})*))?)?)?$"#).expect("generated CARET"));
pub(super) static TILDE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^(?:~>?)[v= ]*(0|[1-9][0-9]{0,256}|x|X|\*)(?:\.(0|[1-9][0-9]{0,256}|x|X|\*)(?:\.(0|[1-9][0-9]{0,256}|x|X|\*)(?:(?:-((?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|0|[1-9][0-9]{0,256})(?:\.(?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|0|[1-9][0-9]{0,256}))*)))?(?:\+([a-zA-Z0-9-]{1,250}(?:\.[a-zA-Z0-9-]{1,250})*))?)?)?$"#).expect("generated TILDE"));
pub(super) static HYPHENRANGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^ {0,1}([v= ]*(0|[1-9][0-9]{0,256}|x|X|\*)(?:\.(0|[1-9][0-9]{0,256}|x|X|\*)(?:\.(0|[1-9][0-9]{0,256}|x|X|\*)(?:(?:-((?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|0|[1-9][0-9]{0,256})(?:\.(?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|0|[1-9][0-9]{0,256}))*)))?(?:\+([a-zA-Z0-9-]{1,250}(?:\.[a-zA-Z0-9-]{1,250})*))?)?)?) {1,1}- {1,1}([v= ]*(0|[1-9][0-9]{0,256}|x|X|\*)(?:\.(0|[1-9][0-9]{0,256}|x|X|\*)(?:\.(0|[1-9][0-9]{0,256}|x|X|\*)(?:(?:-((?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|0|[1-9][0-9]{0,256})(?:\.(?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|0|[1-9][0-9]{0,256}))*)))?(?:\+([a-zA-Z0-9-]{1,250}(?:\.[a-zA-Z0-9-]{1,250})*))?)?)?) {0,1}$"#).expect("generated HYPHENRANGE"));
pub(super) static COMPARATORTRIM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"( {0,1})((?:<|>)?=?) {0,1}([v= ]*([0-9]{1,256})\.([0-9]{1,256})\.([0-9]{1,256})(?:-?((?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|[0-9]{1,256})(?:\.(?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|[0-9]{1,256}))*))?(?:\+([a-zA-Z0-9-]{1,250}(?:\.[a-zA-Z0-9-]{1,250})*))?|[v= ]*(0|[1-9][0-9]{0,256}|x|X|\*)(?:\.(0|[1-9][0-9]{0,256}|x|X|\*)(?:\.(0|[1-9][0-9]{0,256}|x|X|\*)(?:(?:-((?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|0|[1-9][0-9]{0,256})(?:\.(?:[0-9]{0,256}[a-zA-Z-][a-zA-Z0-9-]{0,250}|0|[1-9][0-9]{0,256}))*)))?(?:\+([a-zA-Z0-9-]{1,250}(?:\.[a-zA-Z0-9-]{1,250})*))?)?)?)"#).expect("generated COMPARATORTRIM"));
pub(super) static TILDETRIM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"( {0,1})(?:~>?) {1,1}"#).expect("generated TILDETRIM"));
pub(super) static CARETTRIM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"( {0,1})(?:\^) {1,1}"#).expect("generated CARETTRIM"));
pub(super) static STAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(<|>)?=? {0,1}\*"#).expect("generated STAR"));
pub(super) static GTE0PRE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^ {0,1}>= {0,1}0\.0\.0-0 {0,1}$"#).expect("generated GTE0PRE"));
pub(super) static BUILD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?:\+([a-zA-Z0-9-]{1,250}(?:\.[a-zA-Z0-9-]{1,250})*))"#).expect("generated BUILD"));
pub(super) fn compatibility_warning(issue: &super::profile_compatibility::Issue) -> String {
    let key = format!("{}@{}", issue.name, issue.version);
    format!("Plugin {} is incompatible with dsh {}: requirements {}. Running it may cause crashes or data loss. Update the plugin or install a plugin version compatible with this dsh runtime. To accept this risk explicitly, grant the exact-version exemption for {} on dsh {} with `dsh plugin allow-version` or the plugin manager, then retry the installation or restart dsh. Exact-version exemption: {}.", key, issue.runtime_version, serde_json::to_string(&issue.requirements).expect("JSON compatibility field"), key, issue.runtime_version, if issue.exempted { "active" } else { "not active" })
}
