//! A node view of a YAML document as the `yaml` package's `parseDocument`
//! sees it: scalars keep their style (so a plain `123` key is a number, not
//! a string), and anchors and aliases stay visible. Edits go through
//! `yaml_edit`, which keeps comments.
use yaml_rust2::parser::{Event, MarkedEventReceiver, Parser};
use yaml_rust2::scanner::{Marker, TScalarStyle};

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Scalar { value: String, plain: bool, anchored: bool, tagged: bool },
    /// `tagged`: the collection carries an explicit tag (`!!map`, `!custom`, ...).
    Seq { anchored: bool, tagged: bool, items: Vec<Node> },
    Map { anchored: bool, tagged: bool, pairs: Vec<(Node, Node)> },
    Alias,
}

impl Node {
    /// The string value of a scalar the `yaml` core schema reads as a string.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Node::Scalar { value, plain, tagged: false, .. } if !*plain || !non_string_plain(value) => Some(value),
            Node::Scalar { value, tagged: true, .. } => Some(value),
            _ => None,
        }
    }
    /// Whether the node or anything inside it carries an anchor or is an alias.
    pub fn has_anchor_or_alias(&self) -> bool {
        match self {
            Node::Alias => true,
            Node::Scalar { anchored, .. } => *anchored,
            Node::Seq { anchored, items, .. } => *anchored || items.iter().any(Node::has_anchor_or_alias),
            Node::Map { anchored, pairs, .. } => {
                *anchored || pairs.iter().any(|(k, v)| k.has_anchor_or_alias() || v.has_anchor_or_alias())
            }
        }
    }
    pub fn get(&self, key: &str) -> Option<&Node> {
        match self {
            Node::Map { pairs, .. } => pairs.iter().find(|(k, _)| k.as_str() == Some(key)).map(|(_, v)| v),
            _ => None,
        }
    }
}

/// Whether a plain scalar resolves to a non-string in the YAML 1.2 core schema.
fn non_string_plain(value: &str) -> bool {
    matches!(value, "" | "~" | "null" | "Null" | "NULL" | "true" | "True" | "TRUE" | "false" | "False" | "FALSE")
        || regex_core_number(value)
}

fn regex_core_number(value: &str) -> bool {
    use regex::Regex;
    use std::sync::LazyLock;
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:[-+]?[0-9]+|0o[0-7]+|0x[0-9a-fA-F]+|[-+]?(?:\.[0-9]+|[0-9]+(?:\.[0-9]*)?)(?:[eE][-+]?[0-9]+)?|[-+]?\.(?:inf|Inf|INF)|\.(?:nan|NaN|NAN))$").unwrap()
    });
    NUMBER.is_match(value)
}

/// Whether a node's tag is outside the YAML 1.2 core schema (`!!map`,
/// `!!seq`, `!!str`, `!!int`, `!!float`, `!!bool`, `!!null`), which the
/// `yaml` package reports as an unresolved tag.
fn custom(tag: &Option<yaml_rust2::parser::Tag>) -> bool {
    tag.as_ref().is_some_and(|tag| {
        !(tag.handle == "tag:yaml.org,2002:" && matches!(tag.suffix.as_str(), "map" | "seq" | "str" | "int" | "float" | "bool" | "null"))
    })
}

/// Map pairs are collected as a flat list, then folded into (key, value).
struct FlatMap {
    anchored: bool,
    tagged: bool,
    nodes: Vec<Node>,
}

enum Frame {
    Seq(bool, bool, Vec<Node>),
    Map(FlatMap),
}

#[derive(Default)]
struct Receiver {
    frames: Vec<Frame>,
    root: Option<Node>,
}

impl Receiver {
    fn add(&mut self, node: Node) {
        match self.frames.last_mut() {
            Some(Frame::Seq(_, _, items)) => items.push(node),
            Some(Frame::Map(map)) => map.nodes.push(node),
            None => {
                if self.root.is_none() {
                    self.root = Some(node);
                }
            }
        }
    }
}

impl MarkedEventReceiver for Receiver {
    fn on_event(&mut self, event: Event, _: Marker) {
        match event {
            Event::Alias(_) => self.add(Node::Alias),
            Event::Scalar(value, style, anchor, tag) => self.add(Node::Scalar {
                value,
                plain: style == TScalarStyle::Plain,
                anchored: anchor > 0,
                tagged: custom(&tag),
            }),
            Event::SequenceStart(anchor, tag) => self.frames.push(Frame::Seq(anchor > 0, custom(&tag), Vec::new())),
            Event::MappingStart(anchor, tag) => self.frames.push(Frame::Map(FlatMap { anchored: anchor > 0, tagged: custom(&tag), nodes: Vec::new() })),
            Event::SequenceEnd => {
                if let Some(Frame::Seq(anchored, tagged, items)) = self.frames.pop() {
                    self.add(Node::Seq { anchored, tagged, items });
                }
            }
            Event::MappingEnd => {
                if let Some(Frame::Map(map)) = self.frames.pop() {
                    let mut pairs = Vec::new();
                    let mut nodes = map.nodes.into_iter();
                    while let Some(key) = nodes.next() {
                        let value = nodes.next().unwrap_or(Node::Scalar { value: String::new(), plain: true, anchored: false, tagged: false });
                        pairs.push((key, value));
                    }
                    self.add(Node::Map { anchored: map.anchored, tagged: map.tagged, pairs });
                }
            }
            _ => {}
        }
    }
}

/// Parse the first document; `Ok(None)` for an empty stream.
pub fn parse(text: &str) -> Result<Option<Node>, String> {
    let mut receiver = Receiver::default();
    let mut parser = Parser::new_from_str(text);
    parser.load(&mut receiver, false).map_err(|error| error.to_string())?;
    Ok(receiver.root)
}

/// How the `yaml` package writes a plain-or-double-quoted string scalar:
/// plain when it reads back as the same string, double-quoted otherwise.
pub fn scalar_text(value: &str) -> String {
    let plain_safe = !value.is_empty()
        && !non_string_plain(value)
        && !value.starts_with(|c: char| "-?:,[]{}#&*!|>'\"%@` \t".contains(c))
        && !value.ends_with([' ', '\t'])
        && !value.contains(": ")
        && !value.contains(" #")
        && !value.ends_with(':')
        && !value.contains(['\n', '\r', '\t'])
        && !(value.starts_with('-') || value.starts_with('?') || value.starts_with(':'));
    if plain_safe {
        value.to_owned()
    } else {
        serde_json::Value::from(value).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_keys_styles_anchors_and_aliases() {
        let node = parse("allowBuilds:\n  a: set this to true or false\n  123: true\n  '456': x\n").unwrap().unwrap();
        let Node::Map { pairs, .. } = node.get("allowBuilds").unwrap() else { panic!() };
        let keys: Vec<Option<&str>> = pairs.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, [Some("a"), None, Some("456")]);
        assert!(!node.has_anchor_or_alias());
        let anchored = parse("allowBuilds:\n  a: &x true\n  b: *x\n").unwrap().unwrap();
        assert!(anchored.get("allowBuilds").unwrap().has_anchor_or_alias());
        assert_eq!(parse("").unwrap(), None);
        assert!(parse("a: [").is_err());
        assert_eq!(scalar_text("node-pty"), "node-pty");
        assert_eq!(scalar_text("@scope/x"), "\"@scope/x\"");
        assert_eq!(scalar_text("true"), "\"true\"");
    }
}
