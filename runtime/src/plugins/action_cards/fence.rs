//! packages/interaction/action-cards/src/fence.ts: the fenced blocks of
//! answer text that offer action cards.
use regex::Regex;
use std::sync::LazyLock;

pub const ACTION_CARD_FENCE: &str = "action-card";

static OPENING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^( {0,3})((?:[-+*]|[0-9]{1,9}[.)]) {1,4})?(`{3,}|~{3,})(.*)$").unwrap());

struct OpenFence {
    closing: Regex,
    outdent: Regex,
    content: Option<Vec<String>>,
}

/// Lowercased leading letters, digits, `_` and `-` of an info string's first word.
fn language_of(info: &str) -> String {
    let trimmed = info.trim();
    let end = trimmed.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-')).unwrap_or(trimmed.len());
    trimmed[..end].to_lowercase()
}

fn opened(line: &str) -> Option<OpenFence> {
    let caps = OPENING.captures(line)?;
    let indent = caps.get(1).map_or("", |m| m.as_str());
    let item = caps.get(2).map(|m| m.as_str());
    let marker = &caps[3];
    let info = caps.get(4).map_or("", |m| m.as_str());
    if marker.starts_with('`') && info.contains('`') {
        return None;
    }
    let width = indent.chars().count() + item.map_or(0, |i| i.chars().count());
    let closing_indent = if item.is_none() { 0 } else { width } + 3;
    let character = regex::escape(&marker[..1]);
    Some(OpenFence {
        closing: Regex::new(&format!("^ {{0,{closing_indent}}}{character}{{{},}}[ \\t]*$", marker.len())).unwrap(),
        outdent: Regex::new(&format!("^ {{0,{width}}}")).unwrap(),
        content: (language_of(info) == ACTION_CARD_FENCE).then(Vec::new),
    })
}

/// `actionCardFences(text)`.
pub fn action_card_fences(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut fence: Option<OpenFence> = None;
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        match &mut fence {
            None => fence = opened(line),
            Some(open) if open.closing.is_match(line) => {
                if let Some(content) = open.content.take() {
                    found.push(content.join("\n"));
                }
                fence = None;
            }
            Some(open) => {
                let outdented = open.outdent.replace(line, "").into_owned();
                if let Some(content) = &mut open.content {
                    content.push(outdented);
                }
            }
        }
    }
    if let Some(content) = fence.and_then(|f| f.content) {
        found.push(content.join("\n"));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::action_card_fences as f;

    #[test]
    fn reads_top_level_fences_in_order() {
        assert_eq!(f("Answer.\n\n```action-card\n{\"a\":1}\n```\n"), ["{\"a\":1}"]);
        assert_eq!(f("x\n~~~~ Action-Card extra words\n{\"b\":2}\n~~~~\nafter"), ["{\"b\":2}"]);
        assert_eq!(f("```action-card{\"c\":3}\n{\"c\":3}\n```"), ["{\"c\":3}"]);
        assert_eq!(f("```action-card\r\n{\"d\":4}\r\n```"), ["{\"d\":4}"]);
        assert_eq!(f("```action-card\n1\n```\ntext\n```action-card\n2\n```"), ["1", "2"]);
    }

    #[test]
    fn outdents_content_and_runs_an_unclosed_fence_to_the_end() {
        assert_eq!(f("  ```action-card\n  {\"a\":1}\n    {\"b\":2}\n   ```"), ["{\"a\":1}\n  {\"b\":2}"]);
        assert_eq!(f("text\n```action-card\n{\"open\":true}"), ["{\"open\":true}"]);
        assert_eq!(f("````action-card\n{\"a\":1}\n```\n````"), ["{\"a\":1}\n```"]);
    }

    #[test]
    fn reads_fences_in_list_items() {
        assert_eq!(f("- ```json\n  {\"a\":1}\n  ```\n\nText.\n\n```action-card\n{\"b\":2}\n```"), ["{\"b\":2}"]);
        assert_eq!(f("10. ```action-card\n    {\"c\":3}\n       ```\nafter"), ["{\"c\":3}"]);
        assert_eq!(f("- ```action-card\n  {\"d\":4}\n      ```\n  ```"), ["{\"d\":4}\n    ```"]);
        assert_eq!(f("1. Step\n   ```action-card\n   {\"e\":5}\n   ```"), ["{\"e\":5}"]);
    }

    #[test]
    fn skips_other_fences() {
        for text in [
            "No card here.",
            "action-card mentioned in prose only",
            "```json\n{\"action-card\":true}\n```",
            "```action-cards\n{}\n```",
            "````md\n```action-card\n{\"e\":5}\n```\n````",
            "    ```action-card\n    {\"f\":6}\n    ```",
            "- Item\n  - Nested\n    ```action-card\n    {\"f\":6}\n    ```",
            "> ```action-card\n> {\"h\":8}\n> ```",
            "```action-card `x`\n{\"g\":7}\n```",
        ] {
            assert!(f(text).is_empty(), "{text}");
        }
    }
}
