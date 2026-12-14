use super::{contract, digits, number, optional, Line, Output, ReadArgs, ReadMeta, WireText};
use crate::{wire::MaybeMissing, wire_json::JsonRef};
use serde::Serialize;

fn language(path: &WireText) -> Option<(&'static str, &'static str)> {
    let base = path.0.rsplit(|&c| c == 47 || c == 92).next()?;
    let dot = base.iter().rposition(|&c| c == 46)?;
    // A lone surrogate cannot fold into a registered extension. Unicode
    // lowercase still matters for valid non-ASCII characters (e.g. Kelvin K).
    let ext = String::from_utf16(&base[dot + 1..]).ok()?.to_lowercase();
    contract::language_entry(&ext)
}
pub fn language_for_path(path: &WireText) -> Option<&'static str> {
    language(path).map(|(grammar, _)| grammar)
}
pub fn lang_from_path(path: &WireText) -> Option<&'static str> {
    language(path).map(|(_, hint)| hint)
}

pub fn presentation_meta(out: &Output) -> ReadMeta {
    ReadMeta {
        f_path: out.path.clone(),
        f_offset: out.offset,
        f_lines: out
            .lines
            .iter()
            .map(|line| Line {
                f_number: line.f_number,
                f_text: line.f_text.clone(),
            })
            .collect(),
        f_totalLines: out.total_lines,
        f_lang: lang_from_path(&out.path)
            .map_or(MaybeMissing::Missing, |s| MaybeMissing::Present(s.into())),
    }
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayMeta<'a> {
    pub path: &'a WireText,
    pub offset: f64,
    pub lines: JsonRef<'a>,
    pub total_lines: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<&'a WireText>,
}
fn integer(value: JsonRef<'_>, min: f64) -> Option<f64> {
    value
        .number()
        .filter(|n| n.is_finite() && n.fract() == 0.0 && *n >= min)
}
pub fn read_meta_from_meta(meta: JsonRef<'_>) -> Option<ReplayMeta<'_>> {
    let path = meta.member("path")?.text()?;
    let offset = integer(meta.member("offset")?, 1.0)?;
    let total_lines = integer(meta.member("totalLines")?, 0.0)?;
    let lines = meta.member("lines")?;
    let lang = match meta.member("lang") {
        None => None,
        Some(value) => Some(value.text()?),
    };
    let mut prev = offset - 1.0;
    for line in lines.items()? {
        let n = integer(line.member("number")?, 1.0)?;
        line.member("text")?.text()?;
        if n <= prev || n > total_lines {
            return None;
        }
        prev = n;
    }
    Some(ReplayMeta {
        path,
        offset,
        lines,
        total_lines,
        lang,
    })
}
#[derive(Serialize)]
pub struct TextContent {
    #[serde(rename = "type")]
    kind: &'static str,
    pub text: WireText,
}
impl TextContent {
    pub fn new(text: WireText) -> Self {
        Self { kind: "text", text }
    }
}
#[derive(Serialize)]
pub struct ReadCard<'a> {
    card: &'static str,
    #[serde(flatten)]
    pub meta: ReplayMeta<'a>,
    pub content: [TextContent; 1],
}
fn body(text: &WireText) -> Option<WireText> {
    let split = text.0.iter().position(|&u| u == 10)?;
    let path = &text.0[..split];
    let path = path.strip_prefix(&[60, 112, 97, 116, 104, 62][..])?;
    path.strip_suffix(&[60, 47, 112, 97, 116, 104, 62][..])?;
    let start: Vec<u16> = "<type>file</type>\n<content>\n".encode_utf16().collect();
    let end: Vec<u16> = "\n</content>".encode_utf16().collect();
    Some(WireText(
        text.0[split + 1..]
            .strip_prefix(start.as_slice())?
            .strip_suffix(end.as_slice())?
            .to_vec(),
    ))
}
pub fn present_result(result: JsonRef<'_>) -> Option<ReadCard<'_>> {
    if result
        .member("isError")
        .is_some_and(|value| match value.kind() {
            crate::wire::JsonKind::Null => false,
            crate::wire::JsonKind::Bool => value.boolean() == Some(true),
            crate::wire::JsonKind::Text => value.text().is_some_and(|s| !s.0.is_empty()),
            crate::wire::JsonKind::Number => value.number().is_some_and(crate::scalar_ops::truth),
            crate::wire::JsonKind::Array | crate::wire::JsonKind::Object => true,
        })
    {
        return None;
    }
    let meta = read_meta_from_meta(result.member("meta")?)?;
    let mut content = result.member("content")?.items()?;
    if content.len() != 1 {
        return None;
    }
    let part = content.next()?;
    if !part
        .member("type")?
        .text()?
        .0
        .iter()
        .copied()
        .eq("text".encode_utf16())
    {
        return None;
    }
    let text = body(part.member("text")?.text()?)?;
    Some(ReadCard {
        card: "read",
        meta,
        content: [TextContent::new(text)],
    })
}
#[derive(Serialize)]
pub struct Location {
    path: WireText,
    line: crate::wire::WireNumber,
}
#[derive(Serialize)]
pub struct CallCard {
    card: &'static str,
    title: WireText,
    kind: &'static str,
    locations: [Location; 1],
}
pub fn present_call(args: &ReadArgs) -> CallCard {
    let offset = optional(&args.offset);
    let first = offset.unwrap_or(1.0);
    let range = match optional(&args.limit) {
        Some(limit) if limit > 0.0 => {
            contract::call_range(&digits(first).0, &digits(first + limit - 1.0).0)
        }
        _ if offset.is_some() => contract::call_start(&digits(first).0),
        _ => WireText(Vec::new()),
    };
    CallCard {
        card: "generic",
        title: contract::call_title(&args.file_path.0, &range.0),
        kind: "read",
        locations: [Location {
            path: args.file_path.clone(),
            line: number(first),
        }],
    }
}
