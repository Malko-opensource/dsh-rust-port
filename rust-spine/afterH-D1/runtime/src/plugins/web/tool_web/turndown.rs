//! turndown 7.2.4 with `@joplin/turndown-plugin-gfm` 1.0.67 and tool-web's
//! own rules, as `fetch.ts` configures them: `headingStyle: 'atx'`,
//! `codeBlockStyle: 'fenced'`, `bulletListMarker: '-'`, every other option
//! at turndown's default. Ported from the published `lib/*.cjs.js` builds.
//!
//! A TypeError the JavaScript would throw (reading a property of `null` in a
//! rule) is `Err(())`; `fetch.ts` renders the omission notice for it.
use super::dom::{parse_document, Dom, Id};

type Thrown = ();

const BLOCK_ELEMENTS: &[&str] = &[
    "ADDRESS", "ARTICLE", "ASIDE", "AUDIO", "BLOCKQUOTE", "BODY", "CANVAS", "CENTER", "DD", "DIR",
    "DIV", "DL", "DT", "FIELDSET", "FIGCAPTION", "FIGURE", "FOOTER", "FORM", "FRAMESET", "H1", "H2",
    "H3", "H4", "H5", "H6", "HEADER", "HGROUP", "HR", "HTML", "ISINDEX", "LI", "MAIN", "MENU", "NAV",
    "NOFRAMES", "NOSCRIPT", "OL", "OUTPUT", "P", "PRE", "SECTION", "TABLE", "TBODY", "TD", "TFOOT",
    "TH", "THEAD", "TR", "UL",
];
const VOID_ELEMENTS: &[&str] = &[
    "AREA", "BASE", "BR", "COL", "COMMAND", "EMBED", "HR", "IMG", "INPUT", "KEYGEN", "LINK", "META",
    "PARAM", "SOURCE", "TRACK", "WBR",
];
const MEANINGFUL_WHEN_BLANK: &[&str] = &[
    "A", "TABLE", "THEAD", "TBODY", "TFOOT", "TH", "TD", "IFRAME", "SCRIPT", "AUDIO", "VIDEO",
];

/// JavaScript `\s`.
fn js_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

fn js_trim(text: &str) -> &str {
    text.trim_matches(js_space)
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn trim_leading_newlines(text: &str) -> &str {
    text.trim_start_matches('\n')
}

fn trim_trailing_newlines(text: &str) -> &str {
    text.trim_end_matches('\n')
}

fn trim_newlines(text: &str) -> &str {
    trim_trailing_newlines(trim_leading_newlines(text))
}

/// `escapeMarkdown`: the escapes applied in order.
pub fn escape_markdown(text: &str) -> String {
    let mut s = text.replace('\\', "\\\\").replace('*', "\\*");
    if s.starts_with('-') {
        s.insert(0, '\\');
    }
    if s.starts_with("+ ") {
        s.insert(0, '\\');
    }
    if s.starts_with('=') {
        s.insert(0, '\\');
    }
    let hashes = s.chars().take_while(|&c| c == '#').count();
    if (1..=6).contains(&hashes) && s[hashes..].starts_with(' ') {
        s.insert(0, '\\');
    }
    s = s.replace('`', "\\`");
    if s.starts_with("~~~") {
        s.insert(0, '\\');
    }
    s = s.replace('[', "\\[").replace(']', "\\]");
    if s.starts_with('>') {
        s.insert(0, '\\');
    }
    s = s.replace('_', "\\_");
    let digits = s.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0 && s[digits..].starts_with(". ") {
        s.insert(digits, '\\');
    }
    s
}

/// `attribute.replace(/(\n+\s*)+/g, '\n')` (empty for none).
fn clean_attribute(attribute: Option<&str>) -> String {
    let Some(attribute) = attribute else { return String::new() };
    let mut out = String::with_capacity(attribute.len());
    let mut chars = attribute.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\n' {
            while chars.peek().is_some_and(|&next| js_space(next)) {
                chars.next();
            }
            out.push('\n');
        } else {
            out.push(c);
        }
    }
    out
}

fn escape_link_destination(destination: &str) -> String {
    let mut escaped = String::with_capacity(destination.len());
    for c in destination.chars() {
        if matches!(c, '<' | '>' | '(' | ')') {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    if escaped.contains(' ') {
        format!("<{escaped}>")
    } else {
        escaped
    }
}

fn escape_link_title(title: &str) -> String {
    title.replace('"', "\\\"")
}

/// `Number(text)` of JavaScript for an attribute value.
fn js_number(text: &str) -> f64 {
    let trimmed = js_trim(text);
    if trimmed.is_empty() {
        return 0.0;
    }
    let lower = trimmed.to_ascii_lowercase();
    for (prefix, radix) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        if let Some(digits) = lower.strip_prefix(prefix) {
            return u64::from_str_radix(digits, radix).map(|n| n as f64).unwrap_or(f64::NAN);
        }
    }
    match trimmed {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    if trimmed.chars().all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | 'e' | 'E')) {
        trimmed.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// A number as `String(number)` prints it.
fn js_number_text(value: f64) -> String {
    if value.is_nan() {
        "NaN".into()
    } else if value.is_infinite() {
        if value > 0.0 { "Infinity".into() } else { "-Infinity".into() }
    } else if value.fract() == 0.0 && value.abs() < 1e21 {
        format!("{}", value as i128)
    } else {
        format!("{value}")
    }
}

/// Per-node state turndown stores on its nodes (`isBlock`, `isCode`, ...).
#[derive(Clone, Default)]
struct Flags {
    is_block: bool,
    is_code: bool,
    is_blank: bool,
    leading: String,
    trailing: String,
}

struct Turndown {
    dom: Dom,
    flags: Vec<Flags>,
}

impl Turndown {
    fn name(&self, id: Id) -> String {
        self.dom.node_name(id)
    }

    fn is_named(&self, id: Id, names: &[&str]) -> bool {
        let name = self.name(id);
        names.contains(&name.as_str())
    }

    fn is_block(&self, id: Id) -> bool {
        self.is_named(id, BLOCK_ELEMENTS)
    }

    fn is_void(&self, id: Id) -> bool {
        self.is_named(id, VOID_ELEMENTS)
    }

    // ---- collapse-whitespace ----

    fn is_pre(&self, id: Id) -> bool {
        self.name(id) == "PRE"
    }

    fn next(&self, prev: Option<Id>, current: Id) -> Option<Id> {
        let dom = &self.dom;
        if prev.is_some_and(|prev| dom.parent(prev) == Some(current)) || self.is_pre(current) {
            return dom.next_sibling(current).or(dom.parent(current));
        }
        dom.first_child(current)
            .or(dom.next_sibling(current))
            .or(dom.parent(current))
    }

    fn remove(&mut self, id: Id) -> Option<Id> {
        let next = self.dom.next_sibling(id).or(self.dom.parent(id));
        self.dom.detach(id);
        next
    }

    fn collapse_whitespace(&mut self, element: Id) -> Result<(), Thrown> {
        if self.dom.first_child(element).is_none() || self.is_pre(element) {
            return Ok(());
        }
        let mut prev_text: Option<Id> = None;
        let mut keep_leading_ws = false;
        let mut prev: Option<Id> = None;
        let mut node = self.next(prev, element).ok_or(())?;
        while node != element {
            match self.dom.node_type(node) {
                3 => {
                    let mut text = collapse_ascii_whitespace(self.dom.text(node));
                    let after_space = prev_text.is_none_or(|prev| self.dom.text(prev).ends_with(' '));
                    if after_space && !keep_leading_ws && text.starts_with(' ') {
                        text.remove(0);
                    }
                    if text.is_empty() {
                        node = self.remove(node).ok_or(())?;
                        continue;
                    }
                    self.dom.set_text(node, text);
                    prev_text = Some(node);
                }
                1 => {
                    if self.is_block(node) || self.name(node) == "BR" {
                        if let Some(prev) = prev_text {
                            let trimmed = self.dom.text(prev).strip_suffix(' ').map(str::to_owned);
                            if let Some(trimmed) = trimmed {
                                self.dom.set_text(prev, trimmed);
                            }
                        }
                        prev_text = None;
                        keep_leading_ws = false;
                    } else if self.is_void(node) || self.is_pre(node) {
                        prev_text = None;
                        keep_leading_ws = true;
                    } else if prev_text.is_some() {
                        keep_leading_ws = false;
                    }
                }
                _ => {
                    node = self.remove(node).ok_or(())?;
                    continue;
                }
            }
            let next = self.next(prev, node).ok_or(())?;
            prev = Some(node);
            node = next;
        }
        if let Some(prev) = prev_text {
            let trimmed = self.dom.text(prev).strip_suffix(' ').map(str::to_owned);
            if let Some(trimmed) = trimmed {
                self.dom.set_text(prev, trimmed);
            }
            if self.dom.text(prev).is_empty() {
                self.remove(prev);
            }
        }
        Ok(())
    }

    // ---- Node(node, options) ----

    fn annotate(&mut self, id: Id) {
        let parent_code = self.dom.parent(id).is_some_and(|parent| self.flags[parent].is_code);
        if !self.dom.is_element(id) {
            // Only `isCode` of a text node is read.
            self.flags[id].is_code = parent_code;
            return;
        }
        let is_block = self.is_block(id);
        let is_code = self.name(id) == "CODE" || parent_code;
        let is_blank = self.is_blank(id);
        let (leading, trailing) = if is_block {
            (String::new(), String::new())
        } else {
            self.flanking_whitespace(id)
        };
        self.flags[id] = Flags {
            is_block,
            is_code,
            is_blank,
            leading,
            trailing,
        };
    }

    fn is_blank(&self, id: Id) -> bool {
        !self.is_void(id)
            && !self.is_named(id, MEANINGFUL_WHEN_BLANK)
            && self.dom.text_content(id).chars().all(js_space)
            && !(self.dom.is_element(id) && self.dom.has_descendant_named(id, VOID_ELEMENTS))
            && !(self.dom.is_element(id) && self.dom.has_descendant_named(id, MEANINGFUL_WHEN_BLANK))
    }

    fn flanking_whitespace(&self, id: Id) -> (String, String) {
        let text = self.dom.text_content(id);
        let edges = edge_whitespace(&text);
        let mut leading = edges.leading;
        let mut trailing = edges.trailing;
        if !edges.leading_ascii.is_empty() && self.is_flanked(id, true) {
            leading = edges.leading_non_ascii;
        }
        if !edges.trailing_ascii.is_empty() && self.is_flanked(id, false) {
            trailing = edges.trailing_non_ascii;
        }
        (leading, trailing)
    }

    fn is_flanked(&self, id: Id, left: bool) -> bool {
        let sibling = if left {
            self.dom.previous_sibling(id)
        } else {
            self.dom.next_sibling(id)
        };
        let Some(sibling) = sibling else { return false };
        let test = |text: &str| if left { text.ends_with(' ') } else { text.starts_with(' ') };
        if self.dom.is_text(sibling) {
            test(self.dom.text(sibling))
        } else if self.dom.is_element(sibling) && !self.is_block(sibling) {
            test(&self.dom.text_content(sibling))
        } else {
            false
        }
    }

    // ---- process ----

    fn process(&mut self, parent: Id) -> Result<String, Thrown> {
        let mut output = String::new();
        for node in self.dom.children(parent) {
            self.annotate(node);
            let replacement = match self.dom.node_type(node) {
                3 => {
                    let text = self.dom.text(node);
                    if self.flags[node].is_code {
                        text.to_owned()
                    } else {
                        escape_markdown(text)
                    }
                }
                1 => self.replacement_for_node(node)?,
                _ => String::new(),
            };
            output = join(&output, &replacement);
        }
        Ok(output)
    }

    fn replacement_for_node(&mut self, node: Id) -> Result<String, Thrown> {
        let rule = self.rule_for(node)?;
        let mut content = self.process(node)?;
        let Flags { leading, trailing, .. } = self.flags[node].clone();
        if !leading.is_empty() || !trailing.is_empty() {
            content = js_trim(&content).to_owned();
        }
        let replaced = self.replace(rule, &content, node)?;
        Ok(format!("{leading}{replaced}{trailing}"))
    }

    // ---- rules, in the order `Rules.forNode` tries them ----

    fn rule_for(&self, node: Id) -> Result<Rule, Thrown> {
        if self.flags[node].is_blank {
            return Ok(Rule::Blank);
        }
        let lower = self.name(node).to_lowercase();
        let named = |names: &[&str]| names.contains(&lower.as_str());
        Ok(if named(&["tr"]) {
            Rule::TableRowWithoutSpanExpansion
        } else if named(&["th", "td"]) {
            Rule::TableCellWithoutSpanExpansion
        } else if self.non_visible(node) {
            Rule::Empty
        } else if self.task_list_item(node)? {
            Rule::TaskListItem
        } else if named(&["thead", "tbody", "tfoot"]) {
            Rule::Content
        } else if named(&["colgroup", "col", "caption"]) {
            Rule::Empty
        } else if lower == "table" {
            Rule::Table
        } else if named(&["del", "s", "strike"]) {
            Rule::Strikethrough
        } else if self.highlighted_code_block(node) {
            Rule::HighlightedCodeBlock
        } else if lower == "p" {
            Rule::Paragraph
        } else if lower == "br" {
            Rule::LineBreak
        } else if named(&["h1", "h2", "h3", "h4", "h5", "h6"]) {
            Rule::Heading
        } else if lower == "blockquote" {
            Rule::Blockquote
        } else if named(&["ul", "ol"]) {
            Rule::List
        } else if lower == "li" {
            Rule::ListItem
        } else if self.fenced_code_block(node) {
            Rule::FencedCodeBlock
        } else if lower == "hr" {
            Rule::HorizontalRule
        } else if self.name(node) == "A" && self.dom.get_attribute(node, "href").is_some_and(|href| !href.is_empty()) {
            Rule::InlineLink
        } else if named(&["em", "i"]) {
            Rule::Emphasis
        } else if named(&["strong", "b"]) {
            Rule::Strong
        } else if self.inline_code(node)? {
            Rule::Code
        } else if lower == "img" {
            Rule::Image
        } else {
            Rule::Default
        })
    }

    /// tool-web's `removeNonVisibleContent` filter.
    fn non_visible(&self, node: Id) -> bool {
        let name = self.name(node);
        if ["SCRIPT", "STYLE", "NOSCRIPT", "TEMPLATE", "IFRAME", "OBJECT", "EMBED"].contains(&name.as_str()) {
            return true;
        }
        if self.dom.has_attribute(node, "hidden")
            || self
                .dom
                .get_attribute(node, "aria-hidden")
                .is_some_and(|value| value.to_lowercase() == "true")
        {
            return true;
        }
        if name == "INPUT"
            && self
                .dom
                .get_attribute(node, "type")
                .is_some_and(|value| value.to_lowercase() == "hidden")
        {
            return true;
        }
        let style = self.dom.get_attribute(node, "style").unwrap_or("");
        if self.dom.get_attribute(node, "style").is_none() {
            return false;
        }
        style.split(';').any(|declaration| {
            let Some(separator) = declaration.find(':') else { return false };
            let property = js_trim(&declaration[..separator]).to_lowercase();
            let value = js_trim(&declaration[separator + 1..]).to_lowercase();
            let value = strip_important(&value);
            (property == "display" && value == "none")
                || (property == "visibility" && (value == "hidden" || value == "collapse"))
        })
    }

    /// GFM `taskListItems` filter.
    fn task_list_item(&self, node: Id) -> Result<bool, Thrown> {
        let parent = self.dom.parent(node).ok_or(())?;
        let grandparent = self.dom.parent(parent);
        let grandparent_li = grandparent.is_some_and(|grandparent| self.name(grandparent) == "LI");
        let checkbox = self.type_property(node).as_deref() == Some("checkbox")
            || self.dom.get_attribute(node, "role") == Some("checkbox");
        let parent_name = self.name(parent);
        Ok(checkbox
            && (parent_name == "LI"
                || (parent_name == "LABEL" && grandparent_li)
                || (parent_name == "SPAN" && grandparent_li)))
    }

    /// The `type` IDL property: an input's lower-cased known type, the raw
    /// attribute where the property reflects it.
    fn type_property(&self, node: Id) -> Option<String> {
        let name = self.name(node);
        let attribute = self.dom.get_attribute(node, "type");
        match name.as_str() {
            "INPUT" => Some(attribute.unwrap_or("text").to_ascii_lowercase()),
            "A" | "LINK" | "OL" | "SCRIPT" | "SOURCE" | "STYLE" | "EMBED" | "OBJECT" => {
                Some(attribute.unwrap_or("").to_owned())
            }
            _ => None,
        }
    }

    fn highlighted_code_block(&self, node: Id) -> bool {
        self.name(node) == "DIV"
            && highlight_language(self.dom.get_attribute(node, "class").unwrap_or("")).is_some()
            && self.dom.first_child(node).is_some_and(|first| self.name(first) == "PRE")
    }

    fn fenced_code_block(&self, node: Id) -> bool {
        self.name(node) == "PRE" && self.dom.first_child(node).is_some_and(|first| self.name(first) == "CODE")
    }

    fn inline_code(&self, node: Id) -> Result<bool, Thrown> {
        let has_siblings = self.dom.previous_sibling(node).is_some() || self.dom.next_sibling(node).is_some();
        let parent = self.dom.parent(node).ok_or(())?;
        let is_code_block = self.name(parent) == "PRE" && !has_siblings;
        Ok(self.name(node) == "CODE" && !is_code_block)
    }

    fn replace(&self, rule: Rule, content: &str, node: Id) -> Result<String, Thrown> {
        let dom = &self.dom;
        Ok(match rule {
            Rule::Blank => {
                if self.flags[node].is_block { "\n\n".into() } else { String::new() }
            }
            Rule::Default => {
                if self.flags[node].is_block {
                    format!("\n\n{content}\n\n")
                } else {
                    content.to_owned()
                }
            }
            Rule::Empty => String::new(),
            Rule::Content => content.to_owned(),
            Rule::TableCellWithoutSpanExpansion => {
                let row = dom.parent(node).ok_or(())?;
                let index = dom.children(row).iter().position(|&child| child == node).ok_or(())?;
                render_table_cell(content, index)
            }
            Rule::TableRowWithoutSpanExpansion => {
                let border = if self.is_table_heading_row(node)? {
                    dom.element_children(node)
                        .into_iter()
                        .filter(|&cell| matches!(self.name(cell).as_str(), "TD" | "TH"))
                        .enumerate()
                        .map(|(index, cell)| render_table_cell(&self.table_border(cell), index))
                        .collect::<String>()
                } else {
                    String::new()
                };
                if border.is_empty() {
                    format!("\n{content}")
                } else {
                    format!("\n{content}\n{border}")
                }
            }
            Rule::TaskListItem => {
                let checked = if self.name(node) == "INPUT" {
                    dom.has_attribute(node, "checked")
                } else {
                    dom.get_attribute(node, "aria-checked") == Some("true")
                };
                format!("{} ", if checked { "[x]" } else { "[ ]" })
            }
            Rule::Table => self.table(content, node)?,
            Rule::Strikethrough => format!("~~{content}~~"),
            Rule::HighlightedCodeBlock => {
                let language = highlight_language(dom.get_attribute(node, "class").unwrap_or("")).unwrap_or_default();
                let code = dom.text_content(dom.first_child(node).ok_or(())?);
                format!("\n\n```{language}\n{code}\n```\n\n")
            }
            Rule::Paragraph => format!("\n\n{content}\n\n"),
            Rule::LineBreak => "  \n".into(),
            Rule::Heading => {
                let level = self.name(node)[1..].parse::<usize>().unwrap_or(0);
                format!("\n\n{} {content}\n\n", "#".repeat(level))
            }
            Rule::Blockquote => format!("\n\n{}\n\n", prefix_lines(trim_newlines(content), "> ")),
            Rule::List => {
                let parent = dom.parent(node).ok_or(())?;
                if self.name(parent) == "LI" && dom.last_element_child(parent) == Some(node) {
                    format!("\n{content}")
                } else {
                    format!("\n\n{content}\n\n")
                }
            }
            Rule::ListItem => {
                let mut prefix = "-   ".to_owned();
                let parent = dom.parent(node).ok_or(())?;
                if self.name(parent) == "OL" {
                    let index = dom.element_children(parent).iter().position(|&child| child == node);
                    let index = index.map_or(-1.0, |index| index as f64);
                    let number = match dom.get_attribute(parent, "start").filter(|start| !start.is_empty()) {
                        Some(start) => js_number(start) + index,
                        None => index + 1.0,
                    };
                    prefix = format!("{}.  ", js_number_text(number));
                }
                let is_paragraph = content.ends_with('\n');
                let mut body = trim_newlines(content).to_owned();
                if is_paragraph {
                    body.push('\n');
                }
                let indent = format!("\n{}", " ".repeat(utf16_len(&prefix)));
                let body = body.replace('\n', &indent);
                let tail = if dom.next_sibling(node).is_some() { "\n" } else { "" };
                format!("{prefix}{body}{tail}")
            }
            Rule::FencedCodeBlock => {
                let code_node = dom.first_child(node).ok_or(())?;
                let class = dom.get_attribute(code_node, "class").unwrap_or("");
                let language = code_language(class);
                let code = dom.text_content(code_node);
                let mut fence_size = 3usize;
                for run in line_start_runs(&code, '`') {
                    if run >= 3 && run >= fence_size {
                        fence_size = run + 1;
                    }
                }
                let fence = "`".repeat(fence_size);
                let body = code.strip_suffix('\n').unwrap_or(&code);
                format!("\n\n{fence}{language}\n{body}\n{fence}\n\n")
            }
            Rule::HorizontalRule => "\n\n* * *\n\n".into(),
            Rule::InlineLink => {
                let href = escape_link_destination(dom.get_attribute(node, "href").unwrap_or(""));
                let title = escape_link_title(&clean_attribute(dom.get_attribute(node, "title")));
                let title_part = if title.is_empty() { String::new() } else { format!(" \"{title}\"") };
                format!("[{content}]({href}{title_part})")
            }
            Rule::Emphasis => {
                if js_trim(content).is_empty() { String::new() } else { format!("_{content}_") }
            }
            Rule::Strong => {
                if js_trim(content).is_empty() { String::new() } else { format!("**{content}**") }
            }
            Rule::Code => inline_code(content),
            Rule::Image => {
                let alt = escape_markdown(&clean_attribute(dom.get_attribute(node, "alt")));
                let src = escape_link_destination(dom.get_attribute(node, "src").unwrap_or(""));
                let title = clean_attribute(dom.get_attribute(node, "title"));
                let title_part = if title.is_empty() {
                    String::new()
                } else {
                    format!(" \"{}\"", escape_link_title(&title))
                };
                if src.is_empty() { String::new() } else { format!("![{alt}]({src}{title_part})") }
            }
        })
    }

    // ---- tables ----

    /// tool-web's `isTableHeadingRow`.
    fn is_table_heading_row(&self, row: Id) -> Result<bool, Thrown> {
        let dom = &self.dom;
        let cells: Vec<Id> = dom
            .element_children(row)
            .into_iter()
            .filter(|&cell| matches!(self.name(cell).as_str(), "TD" | "TH"))
            .collect();
        let section = dom.parent(row).filter(|&section| dom.is_element(section)).ok_or(())?;
        let first_of_table = if self.name(section) == "THEAD" {
            true
        } else {
            let table = dom.parent(section).filter(|&table| dom.is_element(table)).ok_or(())?;
            if self.name(table) != "TABLE" {
                return Err(());
            }
            self.table_rows(table).first() == Some(&row)
        };
        Ok(first_of_table && cells.iter().all(|&cell| self.name(cell) == "TH"))
    }

    /// `(cell.getAttribute('align') || cell.style.textAlign || '').toLowerCase()`.
    fn alignment(&self, cell: Id) -> String {
        let align = self.dom.get_attribute(cell, "align").filter(|align| !align.is_empty());
        match align {
            Some(align) => align.to_lowercase(),
            None => style_text_align(self.dom.get_attribute(cell, "style")).to_lowercase(),
        }
    }

    fn table_border(&self, cell: Id) -> String {
        match self.alignment(cell).as_str() {
            "left" => ":---",
            "right" => "---:",
            "center" => ":---:",
            _ => "---",
        }
        .into()
    }

    /// `HTMLTableElement.rows`: the head's rows, then direct and body rows
    /// in tree order, then the foot's.
    fn table_rows(&self, table: Id) -> Vec<Id> {
        let dom = &self.dom;
        let mut head = Vec::new();
        let mut body = Vec::new();
        let mut foot = Vec::new();
        for child in dom.element_children(table) {
            match self.name(child).as_str() {
                "TR" => body.push(child),
                section @ ("THEAD" | "TBODY" | "TFOOT") => {
                    let rows: Vec<Id> = dom
                        .element_children(child)
                        .into_iter()
                        .filter(|&row| self.name(row) == "TR")
                        .collect();
                    match section {
                        "THEAD" => head.extend(rows),
                        "TFOOT" => foot.extend(rows),
                        _ => body.extend(rows),
                    }
                }
                _ => {}
            }
        }
        head.extend(body);
        head.extend(foot);
        head
    }

    fn column_alignment(&self, table: Id, column: usize) -> Result<String, Thrown> {
        let mut votes: [(&str, i64); 4] = [("left", 0), ("right", 0), ("center", 0), ("", 0)];
        let mut align = String::new();
        for row in self.table_rows(table) {
            let children = self.dom.children(row);
            if column < children.len() {
                let cell = children[column];
                if !self.dom.is_element(cell) {
                    return Err(());
                }
                let cell_alignment = self.alignment(cell);
                let Some(index) = votes.iter().position(|(key, _)| *key == cell_alignment) else {
                    continue;
                };
                votes[index].1 += 1;
                let current = votes.iter().find(|(key, _)| *key == align).map_or(0, |(_, count)| *count);
                if votes[index].1 > current {
                    align = cell_alignment;
                }
            }
        }
        Ok(align)
    }

    fn table_col_count(&self, table: Id) -> usize {
        self.table_rows(table)
            .into_iter()
            .map(|row| self.dom.children(row).len())
            .max()
            .unwrap_or(0)
    }

    fn node_contains(&self, node: Id, types: &[&str], code: bool) -> bool {
        for child in self.dom.children(node) {
            let name = self.name(child);
            let hit = if code { "code".contains(name.as_str()) } else { types.contains(&name.as_str()) };
            if hit || self.node_contains(child, types, code) {
                return true;
            }
        }
        false
    }

    fn node_contains_table(&self, node: Id) -> bool {
        self.dom
            .children(node)
            .into_iter()
            .any(|child| self.name(child) == "TABLE" || self.node_contains_table(child))
    }

    fn table_should_be_html(&self, table: Id) -> bool {
        self.node_contains(table, &[], true)
            || self.node_contains(
                table,
                &["UL", "OL", "H1", "H2", "H3", "H4", "H5", "H6", "HR", "BLOCKQUOTE"],
                false,
            )
    }

    fn table_should_be_skipped(&self, table: Id) -> bool {
        let rows = self.table_rows(table);
        if rows.len() == 1 && self.dom.children(rows[0]).len() <= 1 {
            return true;
        }
        self.node_contains_table(table)
    }

    /// GFM `table` replacement.
    fn table(&self, content: &str, node: Id) -> Result<String, Thrown> {
        let dom = &self.dom;
        if self.table_should_be_html(node) {
            let html = dom.outer_html(node);
            let mut parent = dom.parent(node).ok_or(())?;
            let div = loop {
                if self.name(parent) == "DIV" {
                    break Some(parent);
                }
                match dom.parent(parent) {
                    Some(next) => parent = next,
                    None => break None,
                }
            };
            let wrapped = div.is_some_and(|div| {
                dom.get_attribute(div, "class")
                    .unwrap_or("")
                    .split(|c: char| matches!(c, ' ' | '\t' | '\n' | '\x0c' | '\r'))
                    .any(|class| class == "joplin-table-wrapper")
            });
            return Ok(if wrapped {
                html
            } else {
                format!("\n\n<div class=\"joplin-table-wrapper\">{html}</div>\n\n")
            });
        }
        if self.table_should_be_skipped(node) {
            return Ok(content.to_owned());
        }
        let content = collapse_newline_runs(content);
        let lines: Vec<&str> = js_trim(&content).split('\n').collect();
        let second_line = if lines.len() >= 2 { lines[1] } else { lines[0] };
        let divider = second_line.contains("| ---") || second_line.contains("| :---");
        let columns = self.table_col_count(node);
        let mut empty_header = String::new();
        if columns > 0 && !divider {
            empty_header = format!("|{}\n|", "     |".repeat(columns));
            for column in 0..columns {
                let border = match self.column_alignment(node, column)?.as_str() {
                    "" => "---",
                    "left" => ":---",
                    "right" => "---:",
                    "center" => ":---:",
                    _ => "undefined",
                };
                empty_header.push_str(&format!(" {border} |"));
            }
        }
        let caption = dom
            .query_selector(node, "caption")
            .map(|caption| dom.text_content(caption))
            .filter(|text| !text.is_empty())
            .map(|text| format!("{text}\n\n"))
            .unwrap_or_default();
        let table_content = format!("{empty_header}{content}");
        let table_content = table_content.trim_start_matches(js_space);
        Ok(format!("\n\n{caption}{table_content}\n\n"))
    }
}

#[derive(Clone, Copy, Debug)]
enum Rule {
    Blank,
    Default,
    Empty,
    Content,
    TableCellWithoutSpanExpansion,
    TableRowWithoutSpanExpansion,
    TaskListItem,
    Table,
    Strikethrough,
    HighlightedCodeBlock,
    Paragraph,
    LineBreak,
    Heading,
    Blockquote,
    List,
    ListItem,
    FencedCodeBlock,
    HorizontalRule,
    InlineLink,
    Emphasis,
    Strong,
    Code,
    Image,
}

/// `.replace(/[ \r\n\t]+/g, ' ')`.
fn collapse_ascii_whitespace(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_space = false;
    for c in text.chars() {
        if matches!(c, ' ' | '\r' | '\n' | '\t') {
            if !in_space {
                out.push(' ');
            }
            in_space = true;
        } else {
            out.push(c);
            in_space = false;
        }
    }
    out
}

/// `.replace(/\n+/g, '\n')`.
fn collapse_newline_runs(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut previous_newline = false;
    for c in text.chars() {
        if c == '\n' {
            if !previous_newline {
                out.push('\n');
            }
            previous_newline = true;
        } else {
            out.push(c);
            previous_newline = false;
        }
    }
    out
}

/// `/\s*!important\s*$/u` removed.
fn strip_important(value: &str) -> &str {
    let trimmed = value.trim_end_matches(js_space);
    match trimmed.strip_suffix("!important") {
        Some(rest) => rest.trim_end_matches(js_space),
        None => value,
    }
}

/// `cell.style.textAlign`: the last `text-align` declaration of the inline
/// style, as CSSOM keeps it.
fn style_text_align(style: Option<&str>) -> String {
    let Some(style) = style else { return String::new() };
    let mut value = String::new();
    for declaration in style.split(';') {
        if let Some((property, rest)) = declaration.split_once(':') {
            if js_trim(property).eq_ignore_ascii_case("text-align") {
                value = strip_important(js_trim(rest)).to_owned();
            }
        }
    }
    value
}

/// `(className.match(/language-(\S+)/) || [null, ''])[1]`.
fn code_language(class: &str) -> String {
    let mut search = class;
    while let Some(start) = search.find("language-") {
        let language: String = search[start + "language-".len()..]
            .chars()
            .take_while(|&c| !js_space(c))
            .collect();
        if !language.is_empty() {
            return language;
        }
        search = &search[start + 1..];
    }
    String::new()
}

/// `/highlight-(?:text|source)-([a-z0-9]+)/` on a class name.
fn highlight_language(class: &str) -> Option<String> {
    let mut search = class;
    while let Some(start) = search.find("highlight-") {
        let rest = &search[start + "highlight-".len()..];
        for kind in ["text-", "source-"] {
            if let Some(tail) = rest.strip_prefix(kind) {
                let language: String = tail
                    .chars()
                    .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
                    .collect();
                if !language.is_empty() {
                    return Some(language);
                }
            }
        }
        search = &search[start + 1..];
    }
    None
}

/// `renderTableCell` of tool-web.
fn render_table_cell(content: &str, index: usize) -> String {
    let prefix = if index == 0 { "| " } else { " " };
    let mut escaped = js_trim(content).replace("\n\r", "<br>").replace('\n', "<br>");
    escaped = escape_pipes(&escaped);
    let length = utf16_len(&escaped);
    if length < 3 {
        escaped.push_str(&" ".repeat(3 - length));
    }
    format!("{prefix}{escaped} |")
}

/// `.replace(/\|+/g, '\\|')`.
fn escape_pipes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_pipes = false;
    for c in text.chars() {
        if c == '|' {
            if !in_pipes {
                out.push_str("\\|");
            }
            in_pipes = true;
        } else {
            out.push(c);
            in_pipes = false;
        }
    }
    out
}

fn is_line_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// `.replace(/^/gm, prefix)`.
fn prefix_lines(text: &str, prefix: &str) -> String {
    let mut out = String::with_capacity(text.len() + prefix.len());
    out.push_str(prefix);
    for c in text.chars() {
        out.push(c);
        if is_line_terminator(c) {
            out.push_str(prefix);
        }
    }
    out
}

/// Lengths of the runs of `c` that start a line (`/^c{3,}/gm` candidates).
fn line_start_runs(text: &str, c: char) -> Vec<usize> {
    let mut runs = Vec::new();
    let mut at_line_start = true;
    let mut chars = text.chars().peekable();
    while let Some(current) = chars.next() {
        if at_line_start && current == c {
            let mut run = 1;
            while chars.peek() == Some(&c) {
                chars.next();
                run += 1;
            }
            runs.push(run);
            at_line_start = false;
            continue;
        }
        at_line_start = is_line_terminator(current);
    }
    runs
}

/// turndown's `code` rule replacement.
fn inline_code(content: &str) -> String {
    if content.is_empty() {
        return String::new();
    }
    let content = content.replace("\r\n", " ").replace(['\n', '\r'], " ");
    // `/^ .*?[^ ].* $/`: `.` stops at a line terminator, `[^ ]` does not.
    let chars: Vec<char> = content.chars().collect();
    let spaced_middle = chars.len() >= 3 && chars[0] == ' ' && chars[chars.len() - 1] == ' ' && {
        let middle = &chars[1..chars.len() - 1];
        (0..middle.len()).any(|i| {
            middle[i] != ' '
                && !middle[..i].iter().any(|&c| is_line_terminator(c))
                && !middle[i + 1..].iter().any(|&c| is_line_terminator(c))
        })
    };
    let extra = if content.starts_with('`') || spaced_middle || content.ends_with('`') { " " } else { "" };
    let mut runs: Vec<usize> = Vec::new();
    let mut run = 0usize;
    for c in content.chars() {
        if c == '`' {
            run += 1;
        } else if run > 0 {
            runs.push(run);
            run = 0;
        }
    }
    if run > 0 {
        runs.push(run);
    }
    let mut delimiter = 1usize;
    while runs.contains(&delimiter) {
        delimiter += 1;
    }
    let delimiter = "`".repeat(delimiter);
    format!("{delimiter}{extra}{content}{extra}{delimiter}")
}

struct Edges {
    leading: String,
    leading_ascii: String,
    leading_non_ascii: String,
    trailing: String,
    trailing_non_ascii: String,
    trailing_ascii: String,
}

/// `edgeWhitespace`.
fn edge_whitespace(text: &str) -> Edges {
    let ascii = |c: char| matches!(c, ' ' | '\t' | '\r' | '\n');
    let leading_ascii: String = text.chars().take_while(|&c| ascii(c)).collect();
    let rest = &text[leading_ascii.len()..];
    let leading_non_ascii: String = rest.chars().take_while(|&c| js_space(c)).collect();
    let leading = format!("{leading_ascii}{leading_non_ascii}");
    if leading.len() == text.len() {
        return Edges {
            leading,
            leading_ascii,
            leading_non_ascii,
            trailing: String::new(),
            trailing_non_ascii: String::new(),
            trailing_ascii: String::new(),
        };
    }
    let body_end = text.trim_end_matches(js_space).len();
    let trailing = &text[body_end..];
    let ascii_start = trailing.trim_end_matches(ascii).len();
    Edges {
        leading,
        leading_ascii,
        leading_non_ascii,
        trailing: trailing.to_owned(),
        trailing_non_ascii: trailing[..ascii_start].to_owned(),
        trailing_ascii: trailing[ascii_start..].to_owned(),
    }
}

/// turndown's `join`.
fn join(output: &str, replacement: &str) -> String {
    let s1 = trim_trailing_newlines(output);
    let s2 = trim_leading_newlines(replacement);
    let newlines = (output.len() - s1.len()).max(replacement.len() - s2.len()).min(2);
    format!("{s1}{}{s2}", &"\n\n"[..newlines])
}

/// `turndown.turndown(input)`.
pub fn turndown(input: &str) -> Result<String, Thrown> {
    if input.is_empty() {
        return Ok(String::new());
    }
    let (dom, document) = parse_document(&format!("<x-turndown id=\"turndown-root\">{input}</x-turndown>"));
    let root = dom.element_by_id(document, "turndown-root").ok_or(())?;
    let count = dom.nodes.len();
    let mut state = Turndown {
        dom,
        flags: vec![Flags::default(); count],
    };
    state.collapse_whitespace(root)?;
    let output = state.process(root)?;
    // `postProcess`: the reference-link rule appends nothing (inlined links).
    let output = join(&output, "");
    let output = output.trim_start_matches(['\t', '\r', '\n']);
    let output = output.trim_end_matches(|c: char| matches!(c, '\t' | '\r' | '\n') || js_space(c));
    Ok(output.to_owned())
}
