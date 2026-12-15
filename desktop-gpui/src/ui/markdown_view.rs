//! Markdown blocks ([`crate::model::markdown`]) as GPUI elements.
//!
//! Fenced code is coloured by [`crate::model::highlight`] (plain until the
//! highlight thread's result for the block arrives); links are styled, not
//! opened (file links and previews are a later slice).
use crate::model::{
    highlight::{self, Palette, Token},
    markdown::{Block, Inline, Style},
};
use crate::ui::theme;
use gpui::{
    AnyElement, FontStyle, FontWeight, HighlightStyle, Role, SharedString, StrikethroughStyle, StyledText, UnderlineStyle,
    div, prelude::*, px,
};

/// The platform's monospace family.
pub fn mono_family() -> &'static str {
    if cfg!(target_os = "macos") {
        "Menlo"
    } else if cfg!(windows) {
        "Consolas"
    } else {
        "DejaVu Sans Mono"
    }
}

fn highlight(style: &Style) -> HighlightStyle {
    let mut out = HighlightStyle::default();
    if style.strong {
        out.font_weight = Some(FontWeight::BOLD);
    }
    if style.emphasis {
        out.font_style = Some(FontStyle::Italic);
    }
    if style.code {
        out.background_color = Some(theme::code_background().into());
    }
    if style.strike {
        out.strikethrough = Some(StrikethroughStyle { thickness: px(1.), color: None });
    }
    if style.link.is_some() {
        out.color = Some(theme::accent().into());
        out.underline = Some(UnderlineStyle { thickness: px(1.), color: None, wavy: false });
    }
    out
}

/// One inline run of text with its styles.
pub fn inline(text: &Inline) -> StyledText {
    let highlights: Vec<_> = text.runs.iter().map(|(range, style)| (range.clone(), highlight(style))).collect();
    let mono: Vec<_> = text
        .runs
        .iter()
        .filter(|(_, style)| style.code)
        .map(|(range, _)| (range.clone(), SharedString::from(mono_family())))
        .collect();
    StyledText::new(text.text.clone()).with_highlights(highlights).with_font_family_overrides(mono)
}

/// A code block (fenced or indented).
pub fn code_block(key: &str, lang: Option<&str>, text: &str) -> AnyElement {
    div()
        .id(id(key))
        .role(Role::Code)
        .aria_label(SharedString::from(lang.map_or("Code".to_owned(), |lang| format!("Code: {lang}"))))
        .flex()
        .flex_col()
        .rounded_md()
        .bg(theme::code_background())
        .border_1()
        .border_color(theme::border())
        .when_some(lang.filter(|lang| !lang.is_empty()), |block, lang| {
            block.child(
                div().px_3().pt_1().text_size(px(11.)).text_color(theme::muted()).child(SharedString::from(lang.to_owned())),
            )
        })
        .child(
            div()
                .px_3()
                .py_2()
                .font_family(mono_family())
                .text_size(px(12.5))
                .line_height(px(18.))
                .child(StyledText::new(SharedString::from(text.to_owned())).with_highlights(code_runs(key, lang, text, theme::code_palette()))),
        )
        .into_any_element()
}

/// The coloured runs of a code block's text: the highlight thread's latest
/// result for this block (`key`) when it fits `text`; none while it works.
pub fn code_runs(key: &str, lang: Option<&str>, text: &str, palette: &Palette) -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
    if lang.is_none() {
        return Vec::new();
    }
    let Some(result) = highlight::request(key, lang, text) else { return Vec::new() };
    result.spans_for(text).iter().map(|(range, token)| (range.clone(), token_style(token, palette))).collect()
}

fn token_style(token: &Token, palette: &Palette) -> HighlightStyle {
    HighlightStyle {
        color: token.class.map(|class| gpui::rgb(palette.color(class)).into()),
        font_weight: token.bold.then_some(FontWeight::BOLD),
        font_style: token.italic.then_some(FontStyle::Italic),
        underline: token.underline.then_some(UnderlineStyle { thickness: px(1.), color: None, wavy: false }),
        ..HighlightStyle::default()
    }
}

/// Render blocks as a column of elements; `key` makes their ids unique.
pub fn blocks(key: &str, blocks: &[Block]) -> Vec<AnyElement> {
    blocks.iter().enumerate().map(|(at, item)| block(&format!("{key}.{at}"), item)).collect()
}

fn id(key: &str) -> SharedString {
    SharedString::from(key.to_owned())
}

fn block(key: &str, block: &Block) -> AnyElement {
    match block {
        Block::Heading { level, text } => {
            let size = match level {
                1 => 20.,
                2 => 17.,
                3 => 15.,
                _ => 14.,
            };
            div()
                .id(id(key))
                .role(Role::Heading)
                .aria_level(*level as usize)
                .mt_1()
                .text_size(px(size))
                .font_weight(FontWeight::SEMIBOLD)
                .child(inline(text))
                .into_any_element()
        }
        Block::Paragraph(text) => div().id(id(key)).role(Role::Paragraph).child(inline(text)).into_any_element(),
        Block::Code { lang, text, .. } => code_block(key, lang.as_deref(), text),
        Block::List { ordered, start, tight, items } => div()
            .id(id(key))
            .role(Role::List)
            .flex()
            .flex_col()
            .gap(if *tight { px(2.) } else { px(8.) })
            .children(items.iter().enumerate().map(|(at, item)| {
                let marker = if *ordered { format!("{}.", start + at as u64) } else { "•".to_owned() };
                div()
                    .id(id(&format!("{key}.{at}")))
                    .role(Role::ListItem)
                    .flex()
                    .flex_row()
                    .gap_2()
                    .child(div().min_w(px(16.)).flex_none().text_color(theme::muted()).child(marker))
                    .child(div().flex().flex_col().flex_1().min_w_0().gap_2().children(blocks(&format!("{key}.{at}"), item)))
            }))
            .into_any_element(),
        Block::Quote(children) => div()
            .id(id(key))
            .role(Role::Blockquote)
            .flex()
            .flex_col()
            .gap_2()
            .pl_3()
            .border_l_2()
            .border_color(theme::border())
            .text_color(theme::muted())
            .children(blocks(key, children))
            .into_any_element(),
        Block::Rule => div().id(id(key)).role(Role::Splitter).h(px(1.)).w_full().bg(theme::border()).into_any_element(),
        Block::Table { header, rows } => {
            let row = |cells: &[Inline], head: bool, at: usize| {
                let row_key = format!("{key}.{at}");
                div()
                    .id(id(&row_key))
                    .role(Role::Row)
                    .flex()
                    .flex_row()
                    .border_b_1()
                    .border_color(theme::border())
                    .children(cells.iter().enumerate().map(move |(column, cell)| {
                        div()
                            .id(id(&format!("{row_key}.{column}")))
                            .role(if head { Role::ColumnHeader } else { Role::Cell })
                            .flex_1()
                            .min_w_0()
                            .px_2()
                            .py_1()
                            .when(head, |cell| cell.font_weight(FontWeight::SEMIBOLD))
                            .child(inline(cell))
                    }))
            };
            div()
                .id(id(key))
                .role(Role::Table)
                .flex()
                .flex_col()
                .border_1()
                .border_color(theme::border())
                .rounded_sm()
                .child(row(header, true, 0))
                .children(rows.iter().enumerate().map(|(at, cells)| row(cells, false, at + 1)))
                .into_any_element()
        }
        Block::Html(text) => div().text_color(theme::muted()).child(SharedString::from(text.clone())).into_any_element(),
    }
}
