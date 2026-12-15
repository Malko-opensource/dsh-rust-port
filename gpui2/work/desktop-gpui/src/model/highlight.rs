//! Code-fence syntax highlighting (syntect, pure-Rust `fancy-regex` engine).
//!
//! Ports the language choice and colours of the original client's one
//! highlighter (ui-primitives `markdown/highlight.ts` + ui-theme `shiki.css`):
//! - [`fence_language`]: the fence info string's first word cut at its first
//!   character outside `[A-Za-z0-9_-]` (`render.tsx` `renderCode`);
//! - [`grammar_for_hint`]: the original's `LANG_ALIASES` table, lowercased;
//!   a hint it does not list renders plain there. Here such a hint gets one
//!   more chance through syntect's own name/extension lookup, so every
//!   language in syntect's default set stays reachable (user, E-220);
//! - [`syntax_name`]: the original's grammar id → the syntax that covers it:
//!   syntect's default set plus grammars vendored from bat under
//!   `grammars/` (packed with the defaults by build.rs; E-221). `None`: no
//!   grammar → plain text;
//! - the theme is shiki's `css-variables` theme (scope → token class) and
//!   [`Palette::LIGHT`]/[`Palette::DARK`] are the `--shiki-token-*` values.
//!
//! Highlighting runs on one background thread ([`request`]): it loads the
//! syntax set once, keeps an incremental session per code block (only lines
//! added since the last request are parsed, as `StreamingHighlightSession`
//! does), and publishes results that the UI picks up on its next frame
//! ([`updates`] wakes the views). The UI thread never parses.
use std::{
    collections::HashMap,
    ops::Range,
    str::FromStr,
    sync::{Arc, Condvar, Mutex, OnceLock},
};
use syntect::{
    highlighting::{
        Color, FontStyle, HighlightState, Highlighter, RangedHighlightIterator, ScopeSelectors, StyleModifier, Theme,
        ThemeItem, ThemeSettings,
    },
    parsing::{ParseState, ScopeStack, SyntaxReference, SyntaxSet},
};

/// The fence's language word as the original keeps it: the info string's
/// first word up to its first character outside `[A-Za-z0-9_-]`; `None` when
/// that leaves nothing.
pub fn fence_language(info_word: &str) -> Option<&str> {
    let end = info_word.find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')).unwrap_or(info_word.len());
    (end > 0).then(|| &info_word[..end])
}

/// The original's `LANG_ALIASES` (highlight.ts): hint → grammar id.
const LANG_ALIASES: &[(&str, &str)] = &[
    ("typescript", "typescript"), ("ts", "typescript"), ("tsx", "typescript"), ("javascript", "typescript"),
    ("js", "typescript"), ("jsx", "typescript"), ("shellscript", "shellscript"), ("bash", "shellscript"),
    ("sh", "shellscript"), ("shell", "shellscript"), ("zsh", "shellscript"), ("json", "json"), ("jsonc", "json"),
    ("py", "python"), ("python", "python"), ("rb", "ruby"), ("ruby", "ruby"), ("go", "go"), ("rs", "rust"),
    ("rust", "rust"), ("java", "java"), ("c", "c"), ("cpp", "cpp"), ("cs", "csharp"), ("csharp", "csharp"),
    ("kotlin", "kotlin"), ("swift", "swift"), ("php", "php"), ("yaml", "yaml"), ("yml", "yaml"), ("toml", "toml"),
    ("ini", "ini"), ("md", "markdown"), ("markdown", "markdown"), ("mdx", "mdx"), ("html", "html"), ("css", "css"),
    ("scss", "scss"), ("less", "less"), ("sql", "sql"), ("xml", "xml"), ("lua", "lua"), ("bat", "bat"),
    ("batch", "bat"), ("powershell", "powershell"), ("ps1", "powershell"), ("ps", "powershell"), ("fish", "fish"),
    ("properties", "ini"), ("dotenv", "dotenv"), ("env", "dotenv"), ("log", "log"), ("csv", "csv"), ("diff", "diff"),
    ("patch", "diff"), ("http", "http"), ("rst", "rst"), ("latex", "latex"), ("tex", "latex"), ("bibtex", "bibtex"),
    ("bib", "bibtex"), ("asciidoc", "asciidoc"), ("adoc", "asciidoc"), ("r", "r"), ("julia", "julia"), ("jl", "julia"),
    ("dart", "dart"), ("scala", "scala"), ("clojure", "clojure"), ("clj", "clojure"), ("erlang", "erlang"),
    ("erl", "erlang"), ("elixir", "elixir"), ("ex", "elixir"), ("exs", "elixir"), ("haskell", "haskell"),
    ("hs", "haskell"), ("fsharp", "fsharp"), ("fs", "fsharp"), ("fsi", "fsharp"), ("fsx", "fsharp"), ("vb", "vb"),
    ("vbnet", "vb"), ("perl", "perl"), ("pl", "perl"), ("pm", "perl"), ("verilog", "verilog"), ("v", "verilog"),
    ("system-verilog", "system-verilog"), ("systemverilog", "system-verilog"), ("sv", "system-verilog"),
    ("svh", "system-verilog"), ("graphql", "graphql"), ("gql", "graphql"), ("proto", "proto"), ("protobuf", "proto"),
    ("hcl", "hcl"), ("tf", "hcl"), ("tfvars", "hcl"), ("nix", "nix"), ("vue", "vue"), ("svelte", "svelte"),
    ("make", "make"), ("makefile", "make"), ("mk", "make"), ("cmake", "cmake"), ("groovy", "groovy"),
    ("gradle", "groovy"),
];

/// The original's grammar id for a language hint (case-insensitive), or
/// `None` when its alias table does not list the hint.
pub fn grammar_for_hint(hint: &str) -> Option<&'static str> {
    let hint = hint.to_lowercase();
    LANG_ALIASES.iter().find(|(alias, _)| *alias == hint).map(|(_, grammar)| *grammar)
}

/// The syntax (by name) that renders an original grammar id. The JS family
/// uses JavaScript, as the original uses one TypeScript grammar for all of
/// it; scss/less use CSS, mdx uses Markdown (their base languages) and
/// verilog uses SystemVerilog. `None`: no grammar here (ini/properties, F#,
/// VB: no redistributable grammar; PowerShell: bat's grammar does not load
/// with fancy-regex).
pub fn syntax_name(grammar: &str) -> Option<&'static str> {
    Some(match grammar {
        "typescript" => "JavaScript",
        "shellscript" => "Bourne Again Shell (bash)",
        "json" => "JSON",
        "python" => "Python",
        "ruby" => "Ruby",
        "go" => "Go",
        "rust" => "Rust",
        "java" => "Java",
        "c" => "C",
        "cpp" => "C++",
        "csharp" => "C#",
        "php" => "PHP",
        "yaml" => "YAML",
        "markdown" | "mdx" => "Markdown",
        "html" => "HTML",
        "css" | "scss" | "less" => "CSS",
        "sql" => "SQL",
        "xml" => "XML",
        "lua" => "Lua",
        "bat" => "Batch File",
        "diff" => "Diff",
        "rst" => "reStructuredText",
        "latex" => "LaTeX",
        "bibtex" => "BibTeX",
        "r" => "R",
        "scala" => "Scala",
        "clojure" => "Clojure",
        "erlang" => "Erlang",
        "haskell" => "Haskell",
        "perl" => "Perl",
        "make" => "Makefile",
        "groovy" => "Groovy",
        // Vendored grammars (`grammars/`, bat v0.27.0; E-221).
        "kotlin" => "Kotlin",
        "swift" => "Swift",
        "toml" => "TOML",
        "fish" => "Fish",
        "dotenv" => "DotENV",
        "log" => "log",
        "csv" => "Separated Values",
        "http" => "HTTP Request and Response",
        "asciidoc" => "AsciiDoc (Asciidoctor)",
        "julia" => "Julia",
        "dart" => "Dart",
        "elixir" => "Elixir",
        // SystemVerilog is a superset of Verilog; no licensed Verilog grammar.
        "verilog" | "system-verilog" => "SystemVerilog",
        "graphql" => "GraphQL",
        "proto" => "Protocol Buffer",
        "hcl" => "Terraform",
        "nix" => "Nix",
        "vue" => "Vue Component",
        "svelte" => "Svelte",
        "cmake" => "CMake",
        _ => return None,
    })
}

/// syntect's default syntaxes plus the vendored grammars, packed by build.rs
/// in the format of syntect's own default dump (its contexts stay compressed
/// and are unpacked per syntax on first use).
static PACKED_SYNTAXES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/syntaxes.packdump"));

/// The syntax set, loaded once (on the highlight thread in the app).
pub fn syntaxes() -> &'static SyntaxSet {
    static SET: OnceLock<SyntaxSet> = OnceLock::new();
    SET.get_or_init(|| syntect::dumps::from_uncompressed_data(PACKED_SYNTAXES).expect("packed syntax set"))
}

/// The syntax a fence language hint highlights with: the original's alias
/// table first (a listed grammar syntect lacks stays plain), then syntect's
/// own name/extension lookup for hints the table does not list. Plain text
/// resolves to `None` (nothing to colour).
pub fn syntax_for(hint: Option<&str>) -> Option<&'static SyntaxReference> {
    let set = syntaxes();
    let hint = hint?;
    let found = match grammar_for_hint(hint) {
        Some(grammar) => set.find_syntax_by_name(syntax_name(grammar)?),
        None => set.find_syntax_by_token(hint),
    }?;
    (found.name != "Plain Text").then_some(found)
}

/// The colour role of a token: shiki's `css-variables` theme variables.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TokenClass {
    Constant,
    String,
    Comment,
    Keyword,
    Parameter,
    Function,
    StringExpression,
    Punctuation,
    Link,
}

const CLASSES: [TokenClass; 9] = [
    TokenClass::Constant,
    TokenClass::String,
    TokenClass::Comment,
    TokenClass::Keyword,
    TokenClass::Parameter,
    TokenClass::Function,
    TokenClass::StringExpression,
    TokenClass::Punctuation,
    TokenClass::Link,
];

/// One coloured run: its class (`None`: the code's own text colour) and font style.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Token {
    pub class: Option<TokenClass>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

impl Token {
    fn is_plain(&self) -> bool {
        self.class.is_none() && !self.bold && !self.italic && !self.underline
    }
}

/// Token colours as `0xRRGGBB`, from ui-theme `shiki.css`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub constant: u32,
    pub string: u32,
    pub comment: u32,
    pub keyword: u32,
    pub parameter: u32,
    pub function: u32,
    pub string_expression: u32,
    pub punctuation: u32,
    pub link: u32,
}

impl Palette {
    /// `:root` (light) values.
    pub const LIGHT: Palette = Palette {
        constant: 0x1c7ed6,
        string: 0x2f9e44,
        comment: 0x868e96,
        keyword: 0xd6336c,
        parameter: 0xe8590c,
        function: 0x6741d9,
        string_expression: 0x2b8a3e,
        punctuation: 0x495057,
        link: 0x1971c2,
    };
    /// `body[data-ds-dark-theme]` values.
    pub const DARK: Palette = Palette {
        constant: 0x4dabf7,
        string: 0x69db7c,
        comment: 0xadb5bd,
        keyword: 0xfaa2c1,
        parameter: 0xffa94d,
        function: 0xb197fc,
        string_expression: 0x8ce99a,
        punctuation: 0xced4da,
        link: 0x74c0fc,
    };

    pub fn color(&self, class: TokenClass) -> u32 {
        match class {
            TokenClass::Constant => self.constant,
            TokenClass::String => self.string,
            TokenClass::Comment => self.comment,
            TokenClass::Keyword => self.keyword,
            TokenClass::Parameter => self.parameter,
            TokenClass::Function => self.function,
            TokenClass::StringExpression => self.string_expression,
            TokenClass::Punctuation => self.punctuation,
            TokenClass::Link => self.link,
        }
    }
}

/// shiki's `createCssVariablesTheme` token rules (@shikijs/core 4.4.3), in
/// order. `None` is `--shiki-foreground` (the code's own colour); rules whose
/// variable `shiki.css` leaves undefined (inserted/deleted) fall back to it
/// in the browser and are left out here.
const RULES: &[(&str, Option<TokenClass>, u8)] = {
    use TokenClass::*;
    &[
        ("keyword.operator.accessor, meta.group.braces.round.function.arguments, meta.template.expression, markup.fenced_code meta.embedded.block", None, 0),
        ("emphasis", None, ITALIC),
        ("strong, markup.heading.markdown, markup.bold.markdown", None, BOLD),
        ("markup.italic.markdown", None, ITALIC),
        ("meta.link.inline.markdown", Some(Link), UNDERLINE),
        ("string, markup.fenced_code, markup.inline", Some(String), 0),
        ("comment, string.quoted.docstring.multi", Some(Comment), 0),
        ("constant.numeric, constant.language, constant.other.placeholder, constant.character.format.placeholder, variable.language.this, variable.other.object, variable.other.class, variable.other.constant, meta.property-name, meta.property-value, support", Some(Constant), 0),
        ("keyword, storage.modifier, storage.type, storage.control.clojure, entity.name.function.clojure, entity.name.tag.yaml, support.function.node, support.type.property-name.json, punctuation.separator.key-value, punctuation.definition.template-expression", Some(Keyword), 0),
        ("variable.parameter.function", Some(Parameter), 0),
        ("support.function, entity.name.type, entity.other.inherited-class, meta.function-call, meta.instance.constructor, entity.other.attribute-name, entity.name.function, constant.keyword.clojure", Some(Function), 0),
        ("entity.name.tag, string.quoted, string.regexp, string.interpolated, string.template, string.unquoted.plain.out.yaml, keyword.other.template", Some(StringExpression), 0),
        ("punctuation.definition.arguments, punctuation.definition.dict, punctuation.separator, meta.function-call.arguments", Some(Punctuation), 0),
        ("markup.underline.link, punctuation.definition.metadata.markdown", Some(Link), 0),
        ("beginning.punctuation.definition.list.markdown", Some(String), 0),
        ("punctuation.definition.string.begin.markdown, punctuation.definition.string.end.markdown, string.other.link.title.markdown, string.other.link.description.markdown", Some(Keyword), 0),
        // syntect's Sublime grammars name two things differently from the
        // VS Code grammars shiki uses: JSON keys (`support.type.property-name.json`
        // there) and Markdown headings (`markup.heading.markdown` there).
        ("meta.structure.dictionary.key.json string.quoted.double.json", Some(Keyword), 0),
        ("markup.heading", None, BOLD),
    ]
};
const ITALIC: u8 = 1;
const BOLD: u8 = 2;
const UNDERLINE: u8 = 4;

/// A token class travels through syntect as a colour: `r` = 1 + its index
/// (0 = the code's own colour), `a` = 255. Palettes apply at render time, so
/// light/dark needs no second highlighting pass.
fn class_color(class: Option<TokenClass>) -> Color {
    let r = class.map_or(0, |class| 1 + CLASSES.iter().position(|known| *known == class).unwrap() as u8);
    Color { r, g: 0, b: 0, a: 255 }
}

fn class_of(color: Color) -> Option<TokenClass> {
    (color.r as usize).checked_sub(1).and_then(|at| CLASSES.get(at).copied())
}

/// The class-encoding theme, built once.
pub fn theme() -> &'static Theme {
    static THEME: OnceLock<Theme> = OnceLock::new();
    THEME.get_or_init(|| Theme {
        name: Some("css-variables".into()),
        author: None,
        settings: ThemeSettings { foreground: Some(class_color(None)), ..ThemeSettings::default() },
        scopes: RULES
            .iter()
            .map(|(selectors, class, font)| {
                let mut font_style = FontStyle::empty();
                font_style.set(FontStyle::ITALIC, font & ITALIC != 0);
                font_style.set(FontStyle::BOLD, font & BOLD != 0);
                font_style.set(FontStyle::UNDERLINE, font & UNDERLINE != 0);
                ThemeItem {
                    scope: ScopeSelectors::from_str(selectors).expect("theme selectors parse"),
                    style: StyleModifier {
                        // Font-only rules keep the colour already chosen.
                        foreground: (class.is_some() || *font == 0).then(|| class_color(*class)),
                        background: None,
                        font_style: (*font != 0).then_some(font_style),
                    },
                }
            })
            .collect(),
    })
}

/// Lines at least this long (UTF-16 units in the original; bytes here)
/// render uncoloured and leave the parser state unchanged
/// (`TOKENIZE_MAX_LINE_LENGTH`).
pub const MAX_LINE_LENGTH: usize = 1000;

/// Highlighted runs over a code text: byte ranges into `text`, sorted,
/// non-overlapping, uncoloured gaps left out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Highlighted {
    pub text: String,
    pub spans: Vec<(Range<usize>, Token)>,
}

impl Highlighted {
    /// The runs usable for `current`: all of them when this result was made
    /// for `current` or a prefix of it (a growing streamed block shows its
    /// highlighted part while the rest catches up); none otherwise.
    pub fn spans_for(&self, current: &str) -> &[(Range<usize>, Token)] {
        if current.starts_with(self.text.as_str()) { &self.spans } else { &[] }
    }
}

/// An incremental highlighter for one block: complete lines are parsed once,
/// the unfinished last line again on every update (`StreamingHighlightSession`).
pub struct Session {
    syntax: &'static SyntaxReference,
    /// The text up to and including the last newline already parsed.
    prefix: String,
    parse: ParseState,
    state: HighlightState,
    spans: Vec<(Range<usize>, Token)>,
}

impl Session {
    pub fn new(syntax: &'static SyntaxReference) -> Session {
        let highlighter = Highlighter::new(theme());
        Session {
            syntax,
            prefix: String::new(),
            parse: ParseState::new(syntax),
            state: HighlightState::new(&highlighter, ScopeStack::new()),
            spans: Vec::new(),
        }
    }

    /// Highlight `text`, reusing the parsed prefix when `text` extends it.
    pub fn update(&mut self, text: &str) -> Highlighted {
        if !text.starts_with(self.prefix.as_str()) {
            *self = Session::new(self.syntax);
        }
        let highlighter = Highlighter::new(theme());
        let set = syntaxes();
        let start = self.prefix.len();
        let rest = &text[start..];
        let complete = rest.rfind('\n').map_or(0, |at| at + 1);
        let mut offset = start;
        for line in rest[..complete].split_inclusive('\n') {
            line_spans(&mut self.parse, &mut self.state, &highlighter, set, line, offset, &mut self.spans);
            offset += line.len();
        }
        self.prefix.push_str(&rest[..complete]);
        let mut spans = self.spans.clone();
        let tail = &rest[complete..];
        if !tail.is_empty() {
            let (mut parse, mut state) = (self.parse.clone(), self.state.clone());
            line_spans(&mut parse, &mut state, &highlighter, set, tail, offset, &mut spans);
        }
        Highlighted { text: text.to_owned(), spans }
    }
}

fn line_spans(
    parse: &mut ParseState,
    state: &mut HighlightState,
    highlighter: &Highlighter<'_>,
    set: &SyntaxSet,
    line: &str,
    offset: usize,
    out: &mut Vec<(Range<usize>, Token)>,
) {
    if line.trim_end_matches(['\n', '\r']).len() >= MAX_LINE_LENGTH {
        return;
    }
    // A grammar error leaves the line (and the parser) as it was: plain.
    let mut scratch = parse.clone();
    let Ok(ops) = scratch.parse_line(line, set) else { return };
    *parse = scratch;
    for (style, _, range) in RangedHighlightIterator::new(state, &ops, line, highlighter) {
        let token = Token {
            class: class_of(style.foreground),
            bold: style.font_style.contains(FontStyle::BOLD),
            italic: style.font_style.contains(FontStyle::ITALIC),
            underline: style.font_style.contains(FontStyle::UNDERLINE),
        };
        let range = range.start + offset..range.end + offset;
        if token.is_plain() || range.is_empty() {
            continue;
        }
        match out.last_mut() {
            Some((last, last_token)) if last.end == range.start && *last_token == token => last.end = range.end,
            _ => out.push((range, token)),
        }
    }
}

/// Highlight a whole text at once (tests, one-off callers).
pub fn highlight(hint: Option<&str>, text: &str) -> Option<Highlighted> {
    syntax_for(hint).map(|syntax| Session::new(syntax).update(text))
}

// ---------------------------------------------------------------------------
// The background highlighter.

/// Results and sessions kept at most (least recently used go first).
const CAPACITY: usize = 512;

struct Entry {
    hint: Option<String>,
    /// `None`: the hint has no syntax (plain), whatever the text.
    result: Option<Arc<Highlighted>>,
    used: u64,
}

#[derive(Default)]
struct Store {
    results: HashMap<String, Entry>,
    /// Latest wanted (hint, text) per block key with when it was asked;
    /// newest request wins, the most recently asked block goes first and at
    /// most CAPACITY wait (the oldest ask is dropped: a block still on screen
    /// asks again on its next frame).
    pending: HashMap<String, (Option<String>, String, u64)>,
    clock: u64,
}

struct Shared {
    store: Mutex<Store>,
    wake: Condvar,
    updates: tokio::sync::watch::Sender<u64>,
}

fn shared() -> &'static Shared {
    static SHARED: OnceLock<Shared> = OnceLock::new();
    SHARED.get_or_init(|| {
        std::thread::Builder::new().name("dsh-highlight".into()).spawn(worker).expect("spawn the highlight thread");
        Shared { store: Mutex::new(Store::default()), wake: Condvar::new(), updates: tokio::sync::watch::channel(0).0 }
    })
}

/// Start the highlight thread and load the syntax set ahead of the first
/// code block (the original warms its highlighter at plugin boot).
pub fn warm_up() {
    let shared = shared();
    shared.store.lock().unwrap().pending.entry(String::new()).or_insert((None, String::new(), 0));
    shared.wake.notify_one();
}

/// Bumped after every published result: views re-render on a change.
pub fn updates() -> tokio::sync::watch::Receiver<u64> {
    shared().updates.subscribe()
}

/// The latest highlighting of the block `key` for `hint`, when one exists
/// that is usable for `text` (see [`Highlighted::spans_for`]); asks the
/// highlight thread for `text` when the latest is not for exactly `text`.
/// Never parses on the caller's thread.
pub fn request(key: &str, hint: Option<&str>, text: &str) -> Option<Arc<Highlighted>> {
    let shared = shared();
    let mut store = shared.store.lock().unwrap();
    store.clock += 1;
    let clock = store.clock;
    if let Some(entry) = store.results.get_mut(key).filter(|entry| entry.hint.as_deref() == hint) {
        entry.used = clock;
        match &entry.result {
            None => return None,
            Some(result) if result.text == text => return Some(result.clone()),
            Some(_) => {}
        }
    }
    let same = store.pending.get_mut(key).filter(|(had, wanted, _)| had.as_deref() == hint && wanted == text);
    if let Some((_, _, asked)) = same {
        *asked = clock;
    } else {
        store.pending.insert(key.to_owned(), (hint.map(str::to_owned), text.to_owned(), clock));
        if store.pending.len() > CAPACITY {
            let oldest = asked_first(&store.pending, false);
            store.pending.remove(&oldest.unwrap());
        }
        shared.wake.notify_one();
    }
    store.results.get(key).filter(|entry| entry.hint.as_deref() == hint).and_then(|entry| entry.result.clone())
}

/// The latest published result for the block `key`, without asking for more
/// (tests and diagnostics).
pub fn latest(key: &str) -> Option<Arc<Highlighted>> {
    shared().store.lock().unwrap().results.get(key).and_then(|entry| entry.result.clone())
}

/// The most (`newest`) or least recently asked block key of `pending`.
fn asked_first(pending: &HashMap<String, (Option<String>, String, u64)>, newest: bool) -> Option<String> {
    let asked = |(_, (_, _, asked)): &(&String, &(Option<String>, String, u64))| *asked;
    let found = if newest { pending.iter().max_by_key(asked) } else { pending.iter().min_by_key(asked) };
    found.map(|(key, _)| key.clone())
}

fn worker() {
    let shared = shared();
    let mut sessions: HashMap<String, (Option<String>, Session, u64)> = HashMap::new();
    let mut clock = 0u64;
    loop {
        let (key, (hint, text)) = {
            let mut store = shared.store.lock().unwrap();
            loop {
                let newest = asked_first(&store.pending, true);
                if let Some(key) = newest {
                    let (hint, text, _) = store.pending.remove(&key).unwrap();
                    break (key, (hint, text));
                }
                store = shared.wake.wait(store).unwrap();
            }
        };
        let _ = syntaxes();
        if key.is_empty() {
            continue; // warm_up
        }
        clock += 1;
        let result = syntax_for(hint.as_deref()).map(|syntax| {
            let fresh = !matches!(sessions.get(&key), Some((had, session, _)) if *had == hint && std::ptr::eq(session.syntax, syntax));
            if fresh {
                sessions.insert(key.clone(), (hint.clone(), Session::new(syntax), clock));
            }
            let (_, session, used) = sessions.get_mut(&key).unwrap();
            *used = clock;
            Arc::new(session.update(&text))
        });
        if sessions.len() > CAPACITY {
            let oldest = sessions.iter().min_by_key(|(_, (_, _, used))| *used).map(|(key, _)| key.clone());
            sessions.remove(&oldest.unwrap());
        }
        {
            let mut store = shared.store.lock().unwrap();
            store.clock += 1;
            let used = store.clock;
            store.results.insert(key, Entry { hint, result, used });
            if store.results.len() > CAPACITY {
                let oldest = store.results.iter().min_by_key(|(_, entry)| entry.used).map(|(key, _)| key.clone());
                store.results.remove(&oldest.unwrap());
            }
        }
        shared.updates.send_modify(|generation| *generation += 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fence_words_are_cut_like_the_original() {
        assert_eq!(fence_language("rust"), Some("rust"));
        assert_eq!(fence_language("c++"), Some("c"));
        assert_eq!(fence_language("system-verilog"), Some("system-verilog"));
        assert_eq!(fence_language("py3_x"), Some("py3_x"));
        assert_eq!(fence_language("{.python}"), None);
        assert_eq!(fence_language(""), None);
    }

    #[test]
    fn hints_resolve_through_the_alias_table() {
        assert_eq!(grammar_for_hint("TS"), Some("typescript"));
        assert_eq!(grammar_for_hint("jsx"), Some("typescript"));
        assert_eq!(grammar_for_hint("zsh"), Some("shellscript"));
        assert_eq!(grammar_for_hint("yml"), Some("yaml"));
        assert_eq!(grammar_for_hint("v"), Some("verilog"));
        assert_eq!(grammar_for_hint("gradle"), Some("groovy"));
        assert_eq!(grammar_for_hint("constructor"), None);
        assert_eq!(LANG_ALIASES.len(), 108);
        let name = |hint: &str| syntax_for(Some(hint)).map(|syntax| syntax.name.as_str());
        assert_eq!(name("ts"), Some("JavaScript"));
        assert_eq!(name("sh"), Some("Bourne Again Shell (bash)"));
        assert_eq!(name("Python"), Some("Python"));
        assert_eq!(name("rs"), Some("Rust"));
        assert_eq!(name("cpp"), Some("C++"));
        assert_eq!(name("cs"), Some("C#"));
        assert_eq!(name("patch"), Some("Diff"));
        assert_eq!(name("makefile"), Some("Makefile"));
        assert_eq!(name("scss"), Some("CSS"));
        // Listed by the original, no grammar here (VB, F#, ini; E-221): plain.
        assert_eq!(name("vb"), None);
        // `fs` is F# in the original (no syntax here), never a syntect extension guess.
        assert_eq!(name("fs"), None);
        // `properties` is the original's ini grammar (no syntax here): plain,
        // although syntect would pick Java Properties by extension.
        assert_eq!(name("properties"), None);
        assert!(syntaxes().find_syntax_by_token("properties").is_some());
        // Not in the original's table: syntect's own lookup.
        assert_eq!(name("tcl"), Some("Tcl"));
        assert_eq!(name("matlab"), Some("MATLAB"));
        assert_eq!(name("ocaml"), Some("OCaml"));
        assert_eq!(name("txt"), None);
        assert_eq!(name("nonsense"), None);
        assert!(syntax_for(None).is_none());
    }

    #[test]
    fn every_mapped_syntax_exists() {
        for (_, grammar) in LANG_ALIASES {
            if let Some(name) = syntax_name(grammar) {
                assert!(syntaxes().find_syntax_by_name(name).is_some(), "{grammar} → {name}");
            }
        }
    }

    fn classes(result: &Highlighted) -> Vec<(&str, Option<TokenClass>)> {
        result.spans.iter().map(|(range, token)| (&result.text[range.clone()], token.class)).collect()
    }

    #[test]
    fn rust_spans() {
        let result = highlight(Some("rust"), "fn main() {\n    // hi\n    let s = \"x\";\n}\n").unwrap();
        let spans = classes(&result);
        assert!(spans.contains(&("fn", Some(TokenClass::Keyword))), "{spans:?}");
        assert!(spans.contains(&("main", Some(TokenClass::Function))), "{spans:?}");
        assert!(spans.contains(&("// hi\n", Some(TokenClass::Comment))), "{spans:?}");
        assert!(spans.contains(&("let", Some(TokenClass::Keyword))), "{spans:?}");
        assert!(spans.iter().any(|(text, class)| text.contains("\"x\"") && *class == Some(TokenClass::StringExpression)), "{spans:?}");
        for pair in result.spans.windows(2) {
            assert!(pair[0].0.end <= pair[1].0.start);
        }
    }

    #[test]
    fn python_and_json_spans() {
        let result = highlight(Some("py"), "def add(a, b):\n    return a + 1\n").unwrap();
        let spans = classes(&result);
        assert!(spans.contains(&("def", Some(TokenClass::Keyword))), "{spans:?}");
        assert!(spans.contains(&("add", Some(TokenClass::Function))), "{spans:?}");
        assert!(spans.contains(&("1", Some(TokenClass::Constant))), "{spans:?}");
        let result = highlight(Some("json"), "{\"a\": true}").unwrap();
        let spans = classes(&result);
        assert!(spans.contains(&("true", Some(TokenClass::Constant))), "{spans:?}");
        assert!(spans.iter().any(|(text, class)| text.contains('a') && *class == Some(TokenClass::Keyword)), "{spans:?}");
    }

    #[test]
    fn shell_spans_and_plain_fallback() {
        let result = highlight(Some("bash"), "# build\nif true; then echo \"hi\"; fi\n").unwrap();
        let spans = classes(&result);
        assert!(spans.contains(&("# build\n", Some(TokenClass::Comment))) || spans.iter().any(|(t, c)| t.starts_with("# build") && *c == Some(TokenClass::Comment)), "{spans:?}");
        assert!(spans.contains(&("if", Some(TokenClass::Keyword))), "{spans:?}");
        assert_eq!(highlight(Some("ini"), "a = 1"), None);
        assert_eq!(highlight(None, "a = 1"), None);
    }

    #[test]
    fn markdown_font_styles() {
        let result = highlight(Some("md"), "# Title\n**bold** *it*\n").unwrap();
        assert!(result.spans.iter().any(|(range, token)| range.start <= 2 && range.end >= 7 && token.bold), "{:?}", result.spans);
        assert!(result.spans.iter().any(|(range, token)| result.text[range.clone()].contains("it") && token.italic), "{:?}", result.spans);
    }

    #[test]
    fn streaming_matches_a_single_pass_and_spans_follow_prefixes() {
        let text = "/* a\n b */\nconst x = 1;\nlet y = 'two';\n";
        let whole = highlight(Some("js"), text).unwrap();
        let mut session = Session::new(syntax_for(Some("js")).unwrap());
        let mut last = Highlighted::default();
        for end in (1..=text.len()).filter(|end| text.is_char_boundary(*end)) {
            last = session.update(&text[..end]);
            assert_eq!(last.text, &text[..end]);
        }
        assert_eq!(last, whole);
        // A non-extension restarts.
        assert_eq!(session.update("let z = 3;"), highlight(Some("js"), "let z = 3;").unwrap());
        assert_eq!(whole.spans_for(&format!("{text}more")).len(), whole.spans.len());
        assert!(whole.spans_for("const").is_empty());
    }

    #[test]
    fn long_lines_stay_plain_and_keep_state() {
        let long = format!("let a = \"{}\";\n", "x".repeat(MAX_LINE_LENGTH));
        let result = highlight(Some("js"), &format!("/* open\n{long}close */ let b;\n")).unwrap();
        let long_start = "/* open\n".len();
        assert!(result.spans.iter().all(|(range, _)| range.end <= long_start || range.start >= long_start + long.len()));
        // The comment opened before the long line still closes after it.
        let after = &result.text[long_start + long.len()..];
        assert!(classes(&result).contains(&("let", Some(TokenClass::Keyword))), "{after}");
        assert!(result.spans.iter().any(|(range, token)| range.start == long_start + long.len() && token.class == Some(TokenClass::Comment)));
    }

    #[test]
    fn palettes_are_the_shiki_sheet() {
        assert_eq!(Palette::LIGHT.color(TokenClass::Keyword), 0xd6336c);
        assert_eq!(Palette::DARK.color(TokenClass::Keyword), 0xfaa2c1);
        assert_eq!(Palette::LIGHT.color(TokenClass::Function), 0x6741d9);
        assert_eq!(Palette::DARK.color(TokenClass::Comment), 0xadb5bd);
        for class in CLASSES {
            assert_eq!(class_of(class_color(Some(class))), Some(class));
        }
        assert_eq!(class_of(class_color(None)), None);
    }

    #[test]
    fn the_newest_ask_goes_first_and_the_oldest_is_dropped() {
        let pending: HashMap<_, _> = [("a", 3), ("b", 1), ("c", 2)].map(|(key, asked)| (key.to_owned(), (None, String::new(), asked))).into();
        assert_eq!(asked_first(&pending, true).as_deref(), Some("a"));
        assert_eq!(asked_first(&pending, false).as_deref(), Some("b"));
        assert_eq!(asked_first(&HashMap::new(), true), None);
    }

    #[test]
    fn waiting_requests_are_bounded_and_the_newest_survive() {
        let text = |at: usize| format!("let bound_{at} = {at};");
        for at in 0..CAPACITY * 2 {
            let _ = request(&format!("bound.{at}"), Some("rust"), &text(at));
            assert!(shared().store.lock().unwrap().pending.len() <= CAPACITY);
        }
        // The newest asks are kept (or already done); the newest block lands.
        let last = CAPACITY * 2 - 1;
        for _ in 0..500 {
            if latest(&format!("bound.{last}")).is_some_and(|result| result.text == text(last)) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("the newest block was never highlighted");
    }

    #[test]
    fn the_background_thread_publishes_results() {
        let updates = updates();
        let text = "fn a() {}";
        assert!(request("test.block", Some("rust"), text).is_none());
        let mut found = None;
        for _ in 0..500 {
            if let Some(result) = request("test.block", Some("rust"), text) {
                found = Some(result);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let found = found.expect("highlighted in time");
        assert_eq!(found.text, text);
        assert!(updates.has_changed().unwrap());
        // A grown text keeps the old result usable until the new one lands.
        let grown = "fn a() {}\nfn b() {}";
        let interim = request("test.block", Some("rust"), grown).unwrap();
        assert!(!interim.spans_for(grown).is_empty());
        // A plain hint publishes "no highlighting" once.
        for _ in 0..500 {
            if request("test.plain", Some("ini"), "a = 1").is_none() && shared().store.lock().unwrap().results.contains_key("test.plain") {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("the plain result was never published");
    }

    /// Samples for the vendored grammars (E-221): fence hint, expected
    /// syntax, code.
    const VENDORED: &[(&str, &str, &str)] = &[
        ("kotlin", "Kotlin", "// note\nfun main() { val x: Int = 42; println(\"hi $x\") }\n"),
        ("swift", "Swift", "// note\nlet answer: Int = 42\nfunc greet(name: String) -> String { return \"hi\" }\n"),
        ("toml", "TOML", "# note\n[package]\nname = \"demo\"\nversion = 1\n"),
        ("fish", "Fish", "# note\nfunction greet\n    echo \"hi $argv\"\nend\n"),
        ("dotenv", "DotENV", "# note\nAPI_URL=\"https://example.test\"\nDEBUG=true\n"),
        ("log", "log", "2026-12-15 10:00:00 ERROR failed to connect to 10.0.0.1\n2026-12-15 10:00:01 INFO \"retry\" done\n"),
        ("csv", "Separated Values", "name,age,city,note\n\"Ann\",42,Seoul,\"x\"\n"),
        ("http", "HTTP Request and Response", "GET /api/items?id=1 HTTP/1.1\nHost: example.test\nAccept: application/json\n"),
        ("asciidoc", "AsciiDoc (Asciidoctor)", "= Title\n\nSome *bold* text and a https://example.test[link].\n\n// note\n"),
        ("julia", "Julia", "# note\nfunction add(x::Int, y) \n    return x + y + 1\nend\ns = \"hi\"\n"),
        ("dart", "Dart", "// note\nvoid main() { final answer = 42; print('hi $answer'); }\n"),
        ("elixir", "Elixir", "# note\ndefmodule Demo do\n  def hello(name), do: \"hi #{name}\" <> :ok\nend\n"),
        ("verilog", "SystemVerilog", "// note\nmodule top(input wire clk);\n  reg [7:0] count = 8'd0;\nendmodule\n"),
        ("system-verilog", "SystemVerilog", "// note\nmodule top(input logic clk);\n  logic [7:0] count = 8'd0;\nendmodule\n"),
        ("graphql", "GraphQL", "# note\nquery Item($id: ID!) { item(id: $id) { name count } }\n"),
        ("proto", "Protocol Buffer", "// note\nsyntax = \"proto3\";\nmessage Item { string name = 1; int32 count = 2; }\n"),
        ("hcl", "Terraform", "# note\nresource \"aws_s3_bucket\" \"b\" {\n  bucket = \"demo\"\n  count  = 2\n}\n"),
        ("nix", "Nix", "# note\n{ pkgs ? import <nixpkgs> {} }:\npkgs.mkShell { name = \"demo\"; buildInputs = [ pkgs.hello ]; }\n"),
        ("vue", "Vue Component", "<template>\n  <div class=\"a\">{{ msg }}</div>\n</template>\n<script>\nexport default { data() { return { msg: 'hi' } } }\n</script>\n"),
        ("svelte", "Svelte", "<script>\n  let count = 0;\n</script>\n<button on:click={() => count += 1}>Clicked {count}</button>\n"),
        ("cmake", "CMake", "# note\ncmake_minimum_required(VERSION 3.20)\nproject(demo LANGUAGES CXX)\nset(NAME \"demo\")\n"),
    ];

    #[test]
    fn vendored_languages_get_a_syntax_and_colours() {
        for (hint, name, code) in VENDORED {
            assert_eq!(syntax_for(Some(hint)).map(|syntax| syntax.name.as_str()), Some(*name), "{hint}");
            let result = highlight(Some(hint), code).unwrap();
            let colours: std::collections::HashSet<_> = result.spans.iter().filter_map(|(_, token)| token.class).collect();
            assert!(colours.len() > 1, "{hint}: {colours:?} in {:?}", classes(&result));
        }
        // The original's other aliases for these grammars.
        let name = |hint: &str| syntax_for(Some(hint)).map(|syntax| syntax.name.as_str());
        for (hint, syntax) in [
            ("env", "DotENV"), ("adoc", "AsciiDoc (Asciidoctor)"), ("jl", "Julia"), ("ex", "Elixir"),
            ("exs", "Elixir"), ("v", "SystemVerilog"), ("sv", "SystemVerilog"), ("systemverilog", "SystemVerilog"),
            ("svh", "SystemVerilog"), ("gql", "GraphQL"), ("protobuf", "Protocol Buffer"), ("tf", "Terraform"),
            ("tfvars", "Terraform"), ("KOTLIN", "Kotlin"),
        ] {
            assert_eq!(name(hint), Some(syntax), "{hint}");
        }
        // Skipped: no redistributable grammar (ini, F#, VB) or not loadable
        // with fancy-regex (PowerShell): plain, as before.
        for hint in ["ini", "properties", "fsharp", "fs", "fsi", "fsx", "vb", "vbnet", "powershell", "ps1", "ps"] {
            assert_eq!(name(hint), None, "{hint}");
        }
    }

    #[test]
    fn the_packed_set_is_the_full_default_set_plus_the_vendored_grammars() {
        let defaults = SyntaxSet::load_defaults_newlines();
        let set = syntaxes();
        for syntax in defaults.syntaxes() {
            assert!(set.find_syntax_by_name(&syntax.name).is_some(), "{}", syntax.name);
        }
        let extras: Vec<_> = set.syntaxes().iter().filter(|s| defaults.find_syntax_by_name(&s.name).is_none()).collect();
        assert_eq!(set.syntaxes().len(), defaults.syntaxes().len() + extras.len());
        assert_eq!(extras.len(), 31, "{:?}", extras.iter().map(|s| &s.name).collect::<Vec<_>>());
        // Every vendored regex compiles with fancy-regex (patterns with
        // back-references to the begin match are compiled per match), and
        // every push/set target links.
        for syntax in set.clone().into_builder().syntaxes() {
            if defaults.find_syntax_by_name(&syntax.name).is_some() {
                continue;
            }
            for context in syntax.contexts.values() {
                for pattern in &context.patterns {
                    if let syntect::parsing::syntax_definition::Pattern::Match(pattern) = pattern {
                        if !pattern.has_captures {
                            let regex = pattern.regex.regex_str();
                            assert!(syntect::parsing::Regex::try_compile(regex).is_none(), "{}: {regex}", syntax.name);
                        }
                    }
                }
            }
        }
        assert!(set.find_unlinked_contexts().is_empty(), "{:?}", set.find_unlinked_contexts());
    }
}
