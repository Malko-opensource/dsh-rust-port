//! The markdown block model of transcript text (toolkit-free).
//!
//! The original renders assistant and user text through `MarkdownText`
//! (packages/client/ui-primitives/src/client/markdown: micromark + GFM).
//! No markdown crate is in the offline cache, so this is a small line-based
//! parser for the subset model replies use: ATX and setext headings,
//! paragraphs (soft breaks, hard breaks), fenced and indented code, bullet
//! and ordered lists (nested, tight or loose), block quotes, thematic
//! breaks, GFM pipe tables, raw HTML blocks and link reference definitions;
//! inline code, strong, emphasis, strikethrough, links, images (their alt
//! text), autolinks and backslash escapes.
//!
//! [`plain_text`] is the original's `extractMarkdownPlainText`
//! (plain-text.ts) over this model; its spec's recorded outputs are the
//! parity cases. Emphasis uses a simplified flanking rule (a run opens before
//! a non-space and closes after one; `_` never inside a word), not the full
//! CommonMark delimiter algorithm; math and footnotes are not parsed.
use std::{collections::HashMap, ops::Range};

/// One inline style run over [`Inline::text`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub strong: bool,
    pub emphasis: bool,
    pub code: bool,
    pub strike: bool,
    /// The destination of a link (or autolink).
    pub link: Option<String>,
}

impl Style {
    pub fn is_plain(&self) -> bool {
        *self == Style::default()
    }
}

/// Text with style runs. Runs cover only styled ranges, in order, never
/// overlapping; a hard break is a `\n` in the text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inline {
    pub text: String,
    pub runs: Vec<(Range<usize>, Style)>,
}

impl Inline {
    fn push(&mut self, text: &str, style: &Style) {
        if text.is_empty() {
            return;
        }
        let start = self.text.len();
        self.text.push_str(text);
        if style.is_plain() {
            return;
        }
        match self.runs.last_mut() {
            Some((range, last)) if range.end == start && last == style => range.end = self.text.len(),
            _ => self.runs.push((start..self.text.len(), style.clone())),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Heading { level: u8, text: Inline },
    Paragraph(Inline),
    /// A fenced or indented code block; `closed` is false while a streamed
    /// fence has not closed yet.
    Code { lang: Option<String>, text: String, closed: bool },
    List { ordered: bool, start: u64, tight: bool, items: Vec<Vec<Block>> },
    Quote(Vec<Block>),
    Rule,
    Table { header: Vec<Inline>, rows: Vec<Vec<Inline>> },
    /// A raw HTML block, shown as its source text.
    Html(String),
}

/// Parse a markdown document into blocks.
pub fn parse(source: &str) -> Vec<Block> {
    let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();
    let mut refs = HashMap::new();
    collect_definitions(&lines, &mut refs);
    Parser { refs: &refs }.blocks(&lines)
}

/// `[label]: destination` lines anywhere in the document (labels are
/// case-insensitive; the first definition wins).
fn collect_definitions(lines: &[&str], refs: &mut HashMap<String, String>) {
    for line in lines {
        let body = strip_quote_markers(line);
        if let Some((label, dest)) = definition(body) {
            refs.entry(label).or_insert(dest);
        }
    }
}

fn strip_quote_markers(mut line: &str) -> &str {
    loop {
        let trimmed = line.trim_start();
        match trimmed.strip_prefix('>') {
            Some(rest) if indent(line) <= 3 => line = rest.strip_prefix(' ').unwrap_or(rest),
            _ => return line,
        }
    }
}

fn definition(line: &str) -> Option<(String, String)> {
    if indent(line) > 3 {
        return None;
    }
    let rest = line.trim_start().strip_prefix('[')?;
    let close = rest.find("]:")?;
    let label = &rest[..close];
    if label.trim().is_empty() || label.contains('[') || label.contains(']') {
        return None;
    }
    let dest = rest[close + 2..].trim();
    let dest = dest.split_whitespace().next()?;
    let dest = dest.strip_prefix('<').and_then(|d| d.strip_suffix('>')).unwrap_or(dest);
    Some((normalize_label(label), dest.to_owned()))
}

fn normalize_label(label: &str) -> String {
    label.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Leading spaces (a tab counts to the next multiple of four).
fn indent(line: &str) -> usize {
    let mut width = 0;
    for ch in line.chars() {
        match ch {
            ' ' => width += 1,
            '\t' => width += 4 - width % 4,
            _ => break,
        }
    }
    width
}

/// Drop up to `width` columns of leading whitespace.
fn dedent(line: &str, width: usize) -> &str {
    let mut taken = 0;
    for (at, ch) in line.char_indices() {
        if taken >= width {
            return &line[at..];
        }
        match ch {
            ' ' => taken += 1,
            '\t' => taken += 4 - taken % 4,
            _ => return &line[at..],
        }
    }
    ""
}

/// The rest of a list item's first line after `columns` columns (its
/// marker and the spaces after it).
fn skip_columns(line: &str, columns: usize) -> &str {
    let mut taken = 0;
    for (at, ch) in line.char_indices() {
        if taken >= columns {
            return &line[at..];
        }
        taken += if ch == '\t' { 4 - taken % 4 } else { 1 };
    }
    ""
}

fn is_blank(line: &str) -> bool {
    line.trim().is_empty()
}

/// An opening fence: its character, length and info string.
fn fence_open(line: &str) -> Option<(char, usize, String)> {
    if indent(line) > 3 {
        return None;
    }
    let body = line.trim_start();
    let ch = body.chars().next().filter(|ch| *ch == '`' || *ch == '~')?;
    let count = body.chars().take_while(|c| *c == ch).count();
    if count < 3 {
        return None;
    }
    let info = body[count..].trim();
    if ch == '`' && info.contains('`') {
        return None;
    }
    Some((ch, count, info.to_owned()))
}

fn fence_close(line: &str, ch: char, count: usize) -> bool {
    if indent(line) > 3 {
        return false;
    }
    let body = line.trim();
    body.chars().take_while(|c| *c == ch).count() >= count && body.chars().all(|c| c == ch)
}

fn heading(line: &str) -> Option<(u8, &str)> {
    if indent(line) > 3 {
        return None;
    }
    let body = line.trim_start();
    let level = body.chars().take_while(|c| *c == '#').count();
    if level == 0 || level > 6 {
        return None;
    }
    let rest = &body[level..];
    if !rest.is_empty() && !rest.starts_with([' ', '\t']) {
        return None;
    }
    let mut text = rest.trim();
    // A closing sequence of `#` preceded by a space is dropped.
    let without = text.trim_end_matches('#');
    if without.len() != text.len() && (without.is_empty() || without.ends_with([' ', '\t'])) {
        text = without.trim_end();
    }
    Some((level as u8, text))
}

fn is_rule(line: &str) -> bool {
    if indent(line) > 3 {
        return false;
    }
    let body: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    let Some(first) = body.chars().next() else { return false };
    matches!(first, '-' | '*' | '_') && body.len() >= 3 && body.chars().all(|c| c == first)
}

/// A setext underline: `=` (level 1) or `-` (level 2).
fn setext(line: &str) -> Option<u8> {
    if indent(line) > 3 {
        return None;
    }
    let body = line.trim();
    if !body.is_empty() && body.chars().all(|c| c == '=') {
        Some(1)
    } else if !body.is_empty() && body.chars().all(|c| c == '-') {
        Some(2)
    } else {
        None
    }
}

/// A list marker: ordered, start number, the marker character (`-*+` or
/// `.)`), and the content column.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Marker {
    ordered: bool,
    start: u64,
    delimiter: char,
    content: usize,
    empty: bool,
}

fn list_marker(line: &str) -> Option<Marker> {
    let lead = indent(line);
    if lead > 3 {
        return None;
    }
    let body = line.trim_start();
    let (ordered, start, delimiter, width) = match body.chars().next()? {
        ch @ ('-' | '*' | '+') => (false, 0, ch, 1),
        ch if ch.is_ascii_digit() => {
            let digits = body.chars().take_while(char::is_ascii_digit).count();
            if digits > 9 {
                return None;
            }
            let delimiter = body[digits..].chars().next()?;
            if delimiter != '.' && delimiter != ')' {
                return None;
            }
            (true, body[..digits].parse().ok()?, delimiter, digits + 1)
        }
        _ => return None,
    };
    let rest = &body[width..];
    if rest.is_empty() || is_blank(rest) {
        return Some(Marker { ordered, start, delimiter, content: lead + width + 1, empty: true });
    }
    if !rest.starts_with([' ', '\t']) {
        return None;
    }
    let spaces = indent(rest);
    // Five or more spaces: the content starts one column after the marker.
    let spaces = if spaces > 4 { 1 } else { spaces };
    Some(Marker { ordered, start, delimiter, content: lead + width + spaces, empty: false })
}

fn is_html_start(line: &str) -> bool {
    if indent(line) > 3 {
        return false;
    }
    let body = line.trim_start();
    let Some(rest) = body.strip_prefix('<') else { return false };
    let rest = rest.strip_prefix('/').unwrap_or(rest);
    rest.starts_with(|c: char| c.is_ascii_alphabetic()) || rest.starts_with("!--")
}

/// The cells of a table row (outer pipes optional; `\|` escapes a pipe).
fn table_cells(line: &str) -> Vec<String> {
    let mut body = line.trim();
    body = body.strip_prefix('|').unwrap_or(body);
    if body.ends_with('|') && !body.ends_with("\\|") {
        body = &body[..body.len() - 1];
    }
    let mut cells = vec![String::new()];
    let mut chars = body.chars().peekable();
    let mut in_code = false;
    while let Some(ch) = chars.next() {
        match ch {
            '\\' if chars.peek() == Some(&'|') => {
                cells.last_mut().unwrap().push('|');
                chars.next();
            }
            '`' => {
                in_code = !in_code;
                cells.last_mut().unwrap().push(ch);
            }
            '|' if !in_code => cells.push(String::new()),
            _ => cells.last_mut().unwrap().push(ch),
        }
    }
    cells.into_iter().map(|cell| cell.trim().to_owned()).collect()
}

fn is_delimiter_row(line: &str) -> bool {
    if !line.contains('-') {
        return false;
    }
    let cells = table_cells(line);
    !cells.is_empty()
        && cells.iter().all(|cell| {
            let inner = cell.trim_start_matches(':').trim_end_matches(':');
            !inner.is_empty() && inner.chars().all(|c| c == '-')
        })
}

struct Parser<'r> {
    refs: &'r HashMap<String, String>,
}

impl Parser<'_> {
    /// Whether `line` starts a block that interrupts a paragraph.
    fn interrupts(&self, line: &str) -> bool {
        heading(line).is_some()
            || fence_open(line).is_some()
            || is_rule(line)
            || (indent(line) <= 3 && line.trim_start().starts_with('>'))
            || list_marker(line).is_some_and(|marker| !marker.empty && (!marker.ordered || marker.start == 1))
            || (is_html_start(line) && line.trim_end().ends_with('>'))
    }

    fn blocks(&self, lines: &[&str]) -> Vec<Block> {
        let mut out = Vec::new();
        let mut at = 0;
        while at < lines.len() {
            let line = lines[at];
            if is_blank(line) {
                at += 1;
                continue;
            }
            if let Some((ch, count, info)) = fence_open(line) {
                let fence_indent = indent(line);
                let mut body = Vec::new();
                let mut closed = false;
                at += 1;
                while at < lines.len() {
                    if fence_close(lines[at], ch, count) {
                        closed = true;
                        at += 1;
                        break;
                    }
                    body.push(dedent(lines[at], fence_indent));
                    at += 1;
                }
                if !closed {
                    while body.last().is_some_and(|line| is_blank(line)) {
                        body.pop();
                    }
                }
                // The language word as the original keeps it (render.tsx renderCode).
                let lang = info.split_whitespace().next().and_then(super::highlight::fence_language).map(str::to_owned);
                out.push(Block::Code { lang, text: body.join("\n"), closed });
                continue;
            }
            if indent(line) >= 4 {
                let mut body = Vec::new();
                while at < lines.len() && (indent(lines[at]) >= 4 || is_blank(lines[at])) {
                    body.push(dedent(lines[at], 4));
                    at += 1;
                }
                while body.last().is_some_and(|line| is_blank(line)) {
                    body.pop();
                }
                out.push(Block::Code { lang: None, text: body.join("\n"), closed: true });
                continue;
            }
            if let Some((level, text)) = heading(line) {
                out.push(Block::Heading { level, text: self.inline(text) });
                at += 1;
                continue;
            }
            if is_rule(line) {
                out.push(Block::Rule);
                at += 1;
                continue;
            }
            if line.trim_start().starts_with('>') {
                let mut inner = Vec::new();
                while at < lines.len() {
                    let current = lines[at];
                    let trimmed = current.trim_start();
                    if indent(current) <= 3 && trimmed.starts_with('>') {
                        let rest = &trimmed[1..];
                        inner.push(rest.strip_prefix(' ').unwrap_or(rest));
                    } else if !is_blank(current) && !inner.last().is_none_or(|last| is_blank(last)) && !self.interrupts(current) {
                        // A lazy paragraph continuation.
                        inner.push(current);
                    } else {
                        break;
                    }
                    at += 1;
                }
                out.push(Block::Quote(self.blocks(&inner)));
                continue;
            }
            if let Some(marker) = list_marker(line) {
                at = self.list(lines, at, marker, &mut out);
                continue;
            }
            if is_html_start(line) {
                let mut body = Vec::new();
                while at < lines.len() && !is_blank(lines[at]) {
                    body.push(lines[at]);
                    at += 1;
                }
                out.push(Block::Html(body.join("\n")));
                continue;
            }
            if line.contains('|') && at + 1 < lines.len() && is_delimiter_row(lines[at + 1]) {
                let header: Vec<Inline> = table_cells(line).iter().map(|cell| self.inline(cell)).collect();
                at += 2;
                let mut rows = Vec::new();
                while at < lines.len() && !is_blank(lines[at]) && lines[at].contains('|') && !self.interrupts(lines[at]) {
                    let mut cells: Vec<Inline> = table_cells(lines[at]).iter().map(|cell| self.inline(cell)).collect();
                    cells.resize(header.len(), Inline::default());
                    rows.push(cells);
                    at += 1;
                }
                out.push(Block::Table { header, rows });
                continue;
            }
            // A paragraph (link reference definitions at its start are dropped).
            let mut body: Vec<&str> = Vec::new();
            while at < lines.len() {
                let current = lines[at];
                if is_blank(current) {
                    break;
                }
                if !body.is_empty() {
                    if let Some(level) = setext(current) {
                        let text = body.iter().map(|line| line.trim()).collect::<Vec<_>>().join("\n");
                        out.push(Block::Heading { level, text: self.inline(&text) });
                        body.clear();
                        at += 1;
                        break;
                    }
                    if self.interrupts(current) {
                        break;
                    }
                }
                if body.is_empty() && definition(current).is_some() {
                    at += 1;
                    continue;
                }
                body.push(current);
                at += 1;
            }
            if !body.is_empty() {
                let text = body.iter().map(|line| line.trim_start()).collect::<Vec<_>>().join("\n");
                out.push(Block::Paragraph(self.inline(text.trim_end())));
            }
        }
        out
    }

    /// One list from `start`; returns the next line index.
    fn list(&self, lines: &[&str], mut at: usize, first: Marker, out: &mut Vec<Block>) -> usize {
        let mut items: Vec<Vec<Block>> = Vec::new();
        let mut loose = false;
        let mut marker = first;
        loop {
            // The item's lines, dedented to its content column.
            let mut body: Vec<&str> = Vec::new();
            let head = lines[at];
            body.push(if marker.empty { "" } else { skip_columns(head, marker.content) });
            at += 1;
            let mut blank_run = false;
            let mut saw_blank_inside = false;
            while at < lines.len() {
                let current = lines[at];
                if is_blank(current) {
                    // An item starting with a blank line ends at a second blank line.
                    if marker.empty && body.len() == 1 {
                        break;
                    }
                    blank_run = true;
                    body.push("");
                    at += 1;
                    continue;
                }
                if indent(current) >= marker.content {
                    if blank_run {
                        saw_blank_inside = true;
                    }
                    blank_run = false;
                    body.push(dedent(current, marker.content));
                    at += 1;
                    continue;
                }
                if !blank_run && list_marker(current).is_none() && !self.interrupts(current) {
                    // Lazy continuation of the item's paragraph.
                    body.push(current.trim_start());
                    at += 1;
                    continue;
                }
                break;
            }
            while body.last().is_some_and(|line| line.is_empty()) {
                body.pop();
            }
            if saw_blank_inside {
                loose = true;
            }
            items.push(self.blocks(&body));
            // The next item of the same list?
            let mut next = at;
            let mut gap = false;
            while next < lines.len() && is_blank(lines[next]) {
                next += 1;
                gap = true;
            }
            match lines.get(next).and_then(|line| list_marker(line)) {
                Some(following)
                    if following.ordered == first.ordered && following.delimiter == first.delimiter && indent(lines[next]) < first.content =>
                {
                    if gap {
                        loose = true;
                    }
                    at = next;
                    marker = following;
                }
                _ => break,
            }
        }
        out.push(Block::List { ordered: first.ordered, start: first.start, tight: !loose, items });
        at
    }

    fn inline(&self, text: &str) -> Inline {
        let mut out = Inline::default();
        self.inline_into(text, &Style::default(), &mut out);
        out
    }

    fn inline_into(&self, text: &str, style: &Style, out: &mut Inline) {
        let bytes = text.as_bytes();
        let mut plain = String::new();
        let mut at = 0;
        let flush = |plain: &mut String, out: &mut Inline| {
            out.push(plain, style);
            plain.clear();
        };
        while at < text.len() {
            let ch = text[at..].chars().next().unwrap();
            match ch {
                '\\' => {
                    let next = text[at + 1..].chars().next();
                    match next {
                        Some('\n') => {
                            plain.push('\n');
                            at += 2;
                        }
                        Some(next) if next.is_ascii_punctuation() => {
                            plain.push(next);
                            at += 1 + next.len_utf8();
                        }
                        _ => {
                            plain.push('\\');
                            at += 1;
                        }
                    }
                }
                '\n' => {
                    // Two trailing spaces make a hard break; otherwise a soft break.
                    let hard = plain.ends_with("  ");
                    let trimmed = plain.trim_end_matches(' ').len();
                    plain.truncate(trimmed);
                    plain.push(if hard { '\n' } else { ' ' });
                    at += 1;
                    while at < text.len() && bytes[at] == b' ' {
                        at += 1;
                    }
                }
                '`' => {
                    let run = text[at..].chars().take_while(|c| *c == '`').count();
                    match find_backtick_run(text, at + run, run) {
                        Some(close) => {
                            flush(&mut plain, out);
                            let mut code = text[at + run..close].replace('\n', " ");
                            if code.len() >= 2 && code.starts_with(' ') && code.ends_with(' ') && !code.trim().is_empty() {
                                code = code[1..code.len() - 1].to_owned();
                            }
                            out.push(&code, &Style { code: true, ..style.clone() });
                            at = close + run;
                        }
                        None => {
                            plain.push_str(&text[at..at + run]);
                            at += run;
                        }
                    }
                }
                '!' if text[at + 1..].starts_with('[') => match self.link(text, at + 1) {
                    Some((label, _dest, end)) => {
                        // An image renders its alt text (attachments are a later slice).
                        let mut alt = Inline::default();
                        self.inline_into(label, &Style::default(), &mut alt);
                        plain.push_str(&alt.text);
                        at = end;
                    }
                    None => {
                        plain.push('!');
                        at += 1;
                    }
                },
                '[' => match self.link(text, at) {
                    Some((label, dest, end)) => {
                        flush(&mut plain, out);
                        self.inline_into(label, &Style { link: Some(dest), ..style.clone() }, out);
                        at = end;
                    }
                    None => {
                        plain.push('[');
                        at += 1;
                    }
                },
                '<' => match autolink(&text[at..]) {
                    Some((dest, len)) => {
                        flush(&mut plain, out);
                        out.push(&text[at + 1..at + len - 1], &Style { link: Some(dest), ..style.clone() });
                        at += len;
                    }
                    None => {
                        plain.push('<');
                        at += 1;
                    }
                },
                'h' | 'w' if style.link.is_none() && literal_autolink_start(text, at) => {
                    let len = literal_autolink(&text[at..]);
                    if len == 0 {
                        plain.push(ch);
                        at += 1;
                    } else {
                        flush(&mut plain, out);
                        let url = &text[at..at + len];
                        let dest = if url.starts_with("www.") { format!("http://{url}") } else { url.to_owned() };
                        out.push(url, &Style { link: Some(dest), ..style.clone() });
                        at += len;
                    }
                }
                '*' | '_' | '~' => {
                    let run = text[at..].chars().take_while(|c| *c == ch).count();
                    match self.emphasis(text, at, ch, run) {
                        Some((width, close)) => {
                            flush(&mut plain, out);
                            let mut inner = style.clone();
                            match (ch, width) {
                                ('~', _) => inner.strike = true,
                                (_, 2) => inner.strong = true,
                                _ => inner.emphasis = true,
                            }
                            // Extra delimiter characters stay literal.
                            out.push(&text[at..at + run - width], style);
                            self.inline_into(&text[at + run..close], &inner, out);
                            at = close + width;
                        }
                        None => {
                            plain.push_str(&text[at..at + run]);
                            at += run;
                        }
                    }
                }
                _ => {
                    plain.push(ch);
                    at += ch.len_utf8();
                }
            }
        }
        flush(&mut plain, out);
    }

    /// `[label](dest)`, `[label][ref]`, `[label][]` or `[label]` with a
    /// definition: the label, the destination and the end offset.
    fn link<'t>(&self, text: &'t str, open: usize) -> Option<(&'t str, String, usize)> {
        let close = matching_bracket(text, open)?;
        let label = &text[open + 1..close];
        let after = &text[close + 1..];
        if let Some(rest) = after.strip_prefix('(') {
            let (dest, used) = destination(rest)?;
            return Some((label, dest, close + 2 + used));
        }
        if let Some(rest) = after.strip_prefix('[') {
            let end = rest.find(']')?;
            let key = if end == 0 { label } else { &rest[..end] };
            let dest = self.refs.get(&normalize_label(key))?;
            return Some((label, dest.clone(), close + 2 + end + 1));
        }
        let dest = self.refs.get(&normalize_label(label))?;
        Some((label, dest.clone(), close + 1))
    }

    /// A closing run for the delimiter run at `at`: the delimiter width used
    /// (1 or 2) and where the closing run starts.
    fn emphasis(&self, text: &str, at: usize, ch: char, run: usize) -> Option<(usize, usize)> {
        let width = if ch == '~' {
            if run != 2 {
                return None;
            }
            2
        } else {
            run.min(2)
        };
        let after = text[at + run..].chars().next()?;
        if after.is_whitespace() {
            return None;
        }
        if ch == '_' && text[..at].chars().next_back().is_some_and(char::is_alphanumeric) {
            return None;
        }
        let delimiter: String = std::iter::repeat_n(ch, width).collect();
        let mut search = at + run;
        while let Some(found) = text[search..].find(&delimiter) {
            let close = search + found;
            // Skip code spans inside.
            if let Some(tick) = text[search..close].find('`') {
                let tick = search + tick;
                let ticks = text[tick..].chars().take_while(|c| *c == '`').count();
                if let Some(end) = find_backtick_run(text, tick + ticks, ticks) {
                    search = end + ticks;
                    continue;
                }
            }
            let before = text[..close].chars().next_back();
            let closing_run = text[close..].chars().take_while(|c| *c == ch).count();
            let next = text[close + closing_run..].chars().next();
            let flanks = before.is_some_and(|c| !c.is_whitespace()) && close > at + run;
            let word_ok = ch != '_' || !next.is_some_and(char::is_alphanumeric);
            // A run of the wrong width (`*a**`) closes only with the same width.
            let width_ok = ch == '~' && closing_run == 2 || ch != '~' && closing_run >= width;
            if flanks && word_ok && width_ok {
                // `**a*` style: a longer closing run closes at its end.
                let close = close + closing_run - width;
                return Some((width, close));
            }
            search = close + closing_run.max(1);
        }
        None
    }
}

fn find_backtick_run(text: &str, from: usize, run: usize) -> Option<usize> {
    let mut at = from;
    while let Some(found) = text[at..].find('`') {
        let start = at + found;
        let len = text[start..].chars().take_while(|c| *c == '`').count();
        if len == run {
            return Some(start);
        }
        at = start + len;
    }
    None
}

fn matching_bracket(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0;
    let mut chars = text[open..].char_indices();
    while let Some((offset, ch)) = chars.next() {
        match ch {
            '\\' => {
                chars.next();
            }
            '`' => {
                let at = open + offset;
                let run = text[at..].chars().take_while(|c| *c == '`').count();
                if let Some(end) = find_backtick_run(text, at + run, run) {
                    let skip = end + run - at - 1;
                    for _ in 0..text[at + 1..at + 1 + skip].chars().count() {
                        chars.next();
                    }
                }
            }
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(open + offset);
                }
            }
            _ => {}
        }
    }
    None
}

/// The destination of `(dest "title")`: the destination and the bytes used
/// after the opening parenthesis, including the closing one.
fn destination(rest: &str) -> Option<(String, usize)> {
    let trimmed = rest.trim_start();
    let lead = rest.len() - trimmed.len();
    if let Some(inner) = trimmed.strip_prefix('<') {
        let end = inner.find('>')?;
        let tail = &inner[end + 1..];
        let close = tail.find(')')?;
        return Some((inner[..end].to_owned(), lead + 1 + end + 1 + close + 1));
    }
    let mut depth = 0usize;
    for (offset, ch) in trimmed.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' if depth == 0 => return Some((trimmed[..offset].to_owned(), lead + offset + 1)),
            ')' => depth -= 1,
            ' ' | '\t' | '\n' if depth == 0 => {
                // An optional title, then `)`.
                let close = trimmed[offset..].find(')')?;
                return Some((trimmed[..offset].to_owned(), lead + offset + close + 1));
            }
            _ => {}
        }
    }
    None
}

/// `<scheme:...>` or `<user@host>`: the destination and the length.
fn autolink(text: &str) -> Option<(String, usize)> {
    let end = text.find('>')?;
    let inner = &text[1..end];
    if inner.is_empty() || inner.contains([' ', '<', '\n']) {
        return None;
    }
    if let Some((scheme, _)) = inner.split_once(':') {
        if scheme.len() >= 2 && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c)) {
            return Some((inner.to_owned(), end + 1));
        }
    }
    if inner.contains('@') && !inner.starts_with('@') && !inner.ends_with('@') {
        return Some((format!("mailto:{inner}"), end + 1));
    }
    None
}

fn literal_autolink_start(text: &str, at: usize) -> bool {
    let rest = &text[at..];
    let boundary = text[..at].chars().next_back().is_none_or(|c| c.is_whitespace() || "*_~(".contains(c));
    boundary && (rest.starts_with("https://") || rest.starts_with("http://") || rest.starts_with("www."))
}

/// The length of a GFM autolink literal at the start of `text` (0: none).
fn literal_autolink(text: &str) -> usize {
    let mut end = text.find(|c: char| c.is_whitespace() || c == '<').unwrap_or(text.len());
    let scheme = if text.starts_with("www.") { 0 } else { text.find("://").map_or(0, |at| at + 3) };
    if end <= scheme + 1 {
        return 0;
    }
    // Trailing punctuation is not part of the link; nor is an unbalanced `)`.
    loop {
        let candidate = &text[..end];
        let last = candidate.chars().next_back().unwrap();
        if "?!.,:*_~'\"".contains(last) {
            end -= last.len_utf8();
        } else if last == ')' && candidate.matches(')').count() > candidate.matches('(').count() {
            end -= 1;
        } else {
            break;
        }
    }
    if end <= scheme + 1 { 0 } else { end }
}

/// `extractMarkdownPlainText` modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlainMode {
    All,
    FirstLine,
    FirstParagraph,
}

fn compact(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn block_text(block: &Block) -> String {
    match block {
        Block::Heading { text, .. } | Block::Paragraph(text) => compact(&text.text),
        Block::Code { text, .. } => text.trim().to_owned(),
        Block::List { items, .. } => items
            .iter()
            .map(|item| item.iter().map(block_text).filter(|text| !text.is_empty()).collect::<Vec<_>>().join(" "))
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
        Block::Quote(children) => blocks_text(children),
        Block::Rule => String::new(),
        Block::Table { header, rows } => std::iter::once(header)
            .chain(rows)
            .map(|row| row.iter().map(|cell| compact(&cell.text)).collect::<Vec<_>>().join("\t"))
            .collect::<Vec<_>>()
            .join("\n"),
        Block::Html(text) => text.clone(),
    }
}

fn blocks_text(blocks: &[Block]) -> String {
    blocks.iter().map(block_text).filter(|text| !text.is_empty()).collect::<Vec<_>>().join("\n\n")
}

fn first_paragraph(blocks: &[Block]) -> Option<String> {
    blocks.iter().find_map(|block| match block {
        Block::Paragraph(text) => Some(compact(&text.text)).filter(|text| !text.is_empty()),
        Block::Quote(children) => first_paragraph(children),
        Block::List { items, .. } => items.iter().find_map(|item| first_paragraph(item)),
        _ => None,
    })
}

/// The original's `extractMarkdownPlainText` over [`parse`].
pub fn plain_text(markdown: &str, mode: PlainMode) -> String {
    let blocks = parse(markdown);
    let joined = blocks_text(&blocks).split('\n').map(str::trim).collect::<Vec<_>>().join("\n");
    let mut all = String::new();
    let mut newlines = 0;
    for ch in joined.chars() {
        if ch == '\n' {
            newlines += 1;
            if newlines <= 2 {
                all.push(ch);
            }
        } else {
            newlines = 0;
            all.push(ch);
        }
    }
    let all = all.trim().to_owned();
    let first_line = || all.split('\n').find(|line| !line.is_empty()).unwrap_or("").to_owned();
    match mode {
        PlainMode::All => all.clone(),
        PlainMode::FirstLine => first_line(),
        PlainMode::FirstParagraph => first_paragraph(&blocks).unwrap_or_else(first_line),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RELEASE: &str = "# Release notes\n\nFirst **paragraph** with [a link](https://example.com) and ![diagram](diagram.png).\n\n- shipped\n- `verified`\n\n```ts\nconst ready = true\n```";

    // ui-primitives/tests/markdown-plain-text.client.spec.ts (recorded outputs).
    #[test]
    fn plain_text_projects_the_document_as_the_original() {
        assert_eq!(
            plain_text(RELEASE, PlainMode::All),
            "Release notes\n\nFirst paragraph with a link and diagram.\n\nshipped\nverified\n\nconst ready = true"
        );
        assert_eq!(plain_text(RELEASE, PlainMode::FirstLine), "Release notes");
        assert_eq!(plain_text(RELEASE, PlainMode::FirstParagraph), "First paragraph with a link and diagram.");
    }

    #[test]
    fn plain_text_keeps_raw_html() {
        let block = "<background-job-complete id=\"trajectory-ui-watch\">\nCommand: pnpm test\nExit code: 0\n</background-job-complete>";
        assert_eq!(plain_text(block, PlainMode::All), block);
        assert_eq!(
            plain_text("**Status:** <span data-state=\"ok\">ready</span>", PlainMode::All),
            "Status: <span data-state=\"ok\">ready</span>"
        );
        assert_eq!(plain_text(block, PlainMode::FirstParagraph), "<background-job-complete id=\"trajectory-ui-watch\">");
    }

    #[test]
    fn plain_text_projects_tables_references_and_breaks() {
        let markdown = "> first\\\n> second with ![diagram][asset] and <span>visible</span>\n\n---\n\n| Name | Value |\n| --- | --- |\n| alpha | `1` |\n\n[asset]: diagram.png";
        assert_eq!(plain_text(markdown, PlainMode::All), "first second with diagram and <span>visible</span>\n\nName\tValue\nalpha\t1");
    }

    fn para(source: &str) -> Inline {
        match parse(source).as_slice() {
            [Block::Paragraph(text)] => text.clone(),
            other => panic!("{other:?}"),
        }
    }

    fn styled(inline: &Inline) -> Vec<(&str, Style)> {
        inline.runs.iter().map(|(range, style)| (&inline.text[range.clone()], style.clone())).collect()
    }

    #[test]
    fn inline_styles_nest_and_escape() {
        let text = para("a **b *c*** `d` ~~e~~ \\*f\\* [g](h) 한**글**자");
        assert_eq!(text.text, "a b c d e *f* g 한글자");
        let runs = styled(&text);
        assert_eq!(runs[0], ("b ", Style { strong: true, ..Default::default() }));
        assert_eq!(runs[1], ("c", Style { strong: true, emphasis: true, ..Default::default() }));
        assert_eq!(runs[2], ("d", Style { code: true, ..Default::default() }));
        assert_eq!(runs[3], ("e", Style { strike: true, ..Default::default() }));
        assert_eq!(runs[4], ("g", Style { link: Some("h".into()), ..Default::default() }));
        assert_eq!(runs[5], ("글", Style { strong: true, ..Default::default() }));
        // `_` inside a word stays literal; an unclosed run stays literal.
        let text = para("snake_case_name and *open");
        assert_eq!(text.text, "snake_case_name and *open");
        assert!(text.runs.is_empty());
        // An intraword `_` does not open, even with a valid closer.
        assert!(para("foo_bar_ baz").runs.is_empty());
    }

    #[test]
    fn breaks_and_autolinks() {
        let text = para("one\ntwo  \nthree <https://a.b> see https://x.y/z).");
        assert_eq!(text.text, "one two\nthree https://a.b see https://x.y/z).");
        assert_eq!(styled(&text)[1].0, "https://x.y/z");
    }

    #[test]
    fn blocks_cover_the_reply_subset() {
        let doc = "Title\n===\n\n## Steps\n1. one\n2. two\n   - nested\n\n* loose\n\n* items\n\n    indented code\n\n```rust\nfn main() {}\n";
        let blocks = parse(doc);
        assert!(matches!(&blocks[0], Block::Heading { level: 1, text } if text.text == "Title"));
        assert!(matches!(&blocks[1], Block::Heading { level: 2, text } if text.text == "Steps"));
        let Block::List { ordered: true, start: 1, tight: true, items } = &blocks[2] else { panic!("{:?}", blocks[2]) };
        assert_eq!(items.len(), 2);
        assert!(matches!(&items[1][1], Block::List { ordered: false, items, .. } if items.len() == 1));
        // The indented line continues the second item (its content column is 2).
        let Block::List { ordered: false, tight: false, items, .. } = &blocks[3] else { panic!("{:?}", blocks[3]) };
        assert_eq!(items.len(), 2);
        assert!(matches!(&items[1][1], Block::Paragraph(text) if text.text == "indented code"));
        assert_eq!(parse("    indented\n\n    code\n")[0], Block::Code { lang: None, text: "indented\n\ncode".into(), closed: true });
        // A streamed fence that has not closed yet is still code.
        assert_eq!(blocks[4], Block::Code { lang: Some("rust".into()), text: "fn main() {}".into(), closed: false });
        // The language word is cut as the original cuts it (`c++` → `c`, `{.py}` → none).
        assert_eq!(parse("```c++ main.cpp
int a;
```
")[0], Block::Code { lang: Some("c".into()), text: "int a;".into(), closed: true });
        assert_eq!(parse("```{.py}
x
```
")[0], Block::Code { lang: None, text: "x".into(), closed: true });
    }
}
