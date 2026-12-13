//! packages/boot/plugin-manager/src/grammar.ts: the `@[label](dsh-plugin:<package>)`
//! mention grammar. Offsets are UTF-16 code units, as in the original.
use super::install_spec::PACKAGE_NAME;
use regex::Regex;
use std::sync::LazyLock;

const PLUGIN_REFERENCE_SCHEME: &str = "dsh-plugin:";
static MENTION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"@\[((?:\\[^\n\r\u{2028}\u{2029}]|[^\\\]])*)\]\((dsh-plugin:[^\s)]+)\)").unwrap());
static ESCAPED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\([^\n\r\u{2028}\u{2029}])").unwrap());

/// One matched canonical mention (`PluginMentionMatch`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginMentionMatch {
    pub start: usize,
    pub end: usize,
    pub package_name: String,
    pub label: String,
}

/// One cited plugin package (`PluginMentionReference`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginMentionReference {
    pub package_name: String,
    pub label: String,
}

/// `isPluginPackageName(value)`.
pub fn is_plugin_package_name(value: &str) -> bool {
    PACKAGE_NAME.is_match(value)
}

/// `formatPluginMention({ packageName, label })`.
pub fn format_plugin_mention(package_name: &str, label: Option<&str>) -> Result<String, String> {
    if !is_plugin_package_name(package_name) {
        return Err(format!("invalid plugin package name {}", serde_json::Value::from(package_name)));
    }
    let label = label.unwrap_or(package_name).replace('\\', "\\\\").replace(']', "\\]");
    Ok(format!("@[{label}]({PLUGIN_REFERENCE_SCHEME}{package_name})"))
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// The byte offset of a UTF-16 offset (clamped to the text).
fn byte_offset(text: &str, units: usize) -> usize {
    let mut count = 0;
    for (index, c) in text.char_indices() {
        if count >= units {
            return index;
        }
        count += c.len_utf16();
    }
    text.len()
}

/// `nextPluginMention(text, from)`.
pub fn next_plugin_mention(text: &str, from: usize) -> Option<PluginMentionMatch> {
    let mut at = byte_offset(text, from);
    while at <= text.len() {
        let caps = MENTION.captures_at(text, at)?;
        let whole = caps.get(0).expect("match");
        let package_name = &caps[2][PLUGIN_REFERENCE_SCHEME.len()..];
        if !is_plugin_package_name(package_name) {
            at = whole.end().max(whole.start() + 1);
            continue;
        }
        let start = utf16_len(&text[..whole.start()]);
        return Some(PluginMentionMatch {
            start,
            end: start + utf16_len(whole.as_str()),
            package_name: package_name.to_owned(),
            label: ESCAPED.replace_all(&caps[1], "$1").into_owned(),
        });
    }
    None
}

/// `packageNameOfPluginMention(mention)`.
pub fn package_name_of_plugin_mention(mention: &str) -> Option<String> {
    next_plugin_mention(mention, 0)
        .filter(|found| found.start == 0 && found.end == utf16_len(mention))
        .map(|found| found.package_name)
}

/// `parsePluginMentions(text)`.
pub fn parse_plugin_mentions(text: &str) -> Vec<PluginMentionReference> {
    let mut references = Vec::new();
    let mut next = next_plugin_mention(text, 0);
    while let Some(found) = next {
        next = next_plugin_mention(text, found.end);
        references.push(PluginMentionReference { package_name: found.package_name, label: found.label });
    }
    references
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(package_name: &str, label: &str) -> PluginMentionReference {
        PluginMentionReference { package_name: package_name.into(), label: label.into() }
    }

    #[test]
    fn round_trips_a_package_and_an_escaped_label() {
        let mention = format_plugin_mention("@acme/plugin", Some("Acme [plugin] \\ one")).unwrap();
        assert_eq!(mention, "@[Acme [plugin\\] \\\\ one](dsh-plugin:@acme/plugin)");
        assert_eq!(parse_plugin_mentions(&format!("Use {mention} now")), [reference("@acme/plugin", "Acme [plugin] \\ one")]);
        assert_eq!(format_plugin_mention("@acme/plugin", None).unwrap(), "@[@acme/plugin](dsh-plugin:@acme/plugin)");
    }

    #[test]
    fn refuses_to_format_a_name_that_is_not_a_bare_package() {
        assert!(is_plugin_package_name("@acme/plugin"));
        assert!(!is_plugin_package_name("@acme/plugin/client"));
        assert_eq!(format_plugin_mention("Bad Name", None).unwrap_err(), "invalid plugin package name \"Bad Name\"");
    }

    #[test]
    fn leaves_a_mention_naming_no_bare_package_as_text() {
        let text = "A @[bad](dsh-plugin:INVALID) and @[ok](dsh-plugin:@acme/plugin) end";
        assert_eq!(parse_plugin_mentions(text), [reference("@acme/plugin", "ok")]);
        assert!(parse_plugin_mentions("no mention").is_empty());
    }

    #[test]
    fn locates_the_nearest_mention_at_or_after_an_offset() {
        let mention = "@[Acme](dsh-plugin:@acme/plugin)";
        let text = format!("{mention} and {mention}");
        let len = mention.len();
        assert_eq!(
            next_plugin_mention(&text, 0),
            Some(PluginMentionMatch { start: 0, end: len, package_name: "@acme/plugin".into(), label: "Acme".into() })
        );
        assert_eq!(next_plugin_mention(&text, 1).map(|m| m.start), Some(len + 5));
        assert_eq!(next_plugin_mention(&text, text.len()), None);
        // UTF-16 offsets.
        assert_eq!(next_plugin_mention(&format!("😀{mention}"), 0).map(|m| (m.start, m.end)), Some((2, len + 2)));
    }

    #[test]
    fn names_the_package_only_for_a_whole_string_mention() {
        let mention = "@[Acme](dsh-plugin:@acme/plugin)";
        assert_eq!(package_name_of_plugin_mention(mention).as_deref(), Some("@acme/plugin"));
        assert_eq!(package_name_of_plugin_mention(&format!(" {mention}")), None);
        assert_eq!(package_name_of_plugin_mention(&format!("{mention} tail")), None);
        assert_eq!(package_name_of_plugin_mention("plain"), None);
    }
}
