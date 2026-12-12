use crate::wire::WireText;
pub const READ_LIMIT: f64 = 2000.0;
pub const STREAM_MIN_SIZE: f64 = 10485760.0;
pub(super) fn positive(name: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend_from_slice(name);
    out.extend(" must be a positive integer".encode_utf16());
    WireText(out)
}
pub(super) const EMPTY_PATH: &str = "file_path must be a non-empty string";
pub(super) fn limit_error(limit: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("limit must be less than or equal to ".encode_utf16());
    out.extend_from_slice(limit);
    WireText(out)
}
pub(super) const DESCRIPTOR: &str = "{\"name\":\"read\",\"guidance\":{\"order\":\"TOOL_READ\",\"text\":\"Use the read tool — not shell commands like cat, sed, head, or tail — to inspect text files. Use offset and limit to read a line range or continue a large file.\",\"retirement\":\"The read tool is no longer available. Its guidance no longer applies.\"},\"description\":\"Read a UTF-8 text file and return line-numbered content.\",\"parameters\":{\"type\":\"object\",\"properties\":{\"file_path\":{\"type\":\"string\",\"description\":\"Path to read, resolved by the filesystem backend.\"},\"offset\":{\"type\":\"number\",\"description\":\"1-based first line to return. Defaults to 1.\"},\"limit\":{\"type\":\"number\",\"description\":null}},\"required\":[\"file_path\"]},\"output\":{\"schema\":{\"type\":\"object\",\"additionalProperties\":false,\"properties\":{\"path\":{\"type\":\"string\",\"description\":\"Canonical absolute path in the filesystem execution world.\"},\"offset\":{\"type\":\"integer\"},\"lines\":{\"type\":\"array\",\"items\":{\"type\":\"object\",\"additionalProperties\":false,\"properties\":{\"number\":{\"type\":\"integer\"},\"text\":{\"type\":\"string\"}},\"required\":[\"number\",\"text\"]}},\"totalLines\":{\"type\":\"integer\"}},\"required\":[\"path\",\"offset\",\"lines\",\"totalLines\"]}}}";
pub(super) fn limit_description(limit: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("Maximum number of lines to return. Defaults to ".encode_utf16());
    out.extend_from_slice(limit);
    out.extend(".".encode_utf16());
    WireText(out)
}
pub(super) fn call_range(first: &[u16], last: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend(" (".encode_utf16());
    out.extend_from_slice(first);
    out.extend(" - ".encode_utf16());
    out.extend_from_slice(last);
    out.extend(")".encode_utf16());
    WireText(out)
}
pub(super) fn call_start(first: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend(" (from line ".encode_utf16());
    out.extend_from_slice(first);
    out.extend(")".encode_utf16());
    WireText(out)
}
pub(super) fn call_title(path: &[u16], range: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("Read ".encode_utf16());
    out.extend_from_slice(path);
    out.extend_from_slice(range);
    WireText(out)
}
pub const READ_MAX_LINE_LENGTH: f64 = 2000.0;
pub const READ_MAX_BYTES: f64 = 51200.0;
pub(super) fn past_end(offset: &[u16], path: &[u16], total: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("offset ".encode_utf16());
    out.extend_from_slice(offset);
    out.extend(" is out of range for \"".encode_utf16());
    out.extend_from_slice(path);
    out.extend("\" (".encode_utf16());
    out.extend_from_slice(total);
    out.extend(" lines)".encode_utf16());
    WireText(out)
}
pub(super) fn capped(offset: &[u16], end: &[u16], next: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("(Output capped. Showing lines ".encode_utf16());
    out.extend_from_slice(offset);
    out.extend("-".encode_utf16());
    out.extend_from_slice(end);
    out.extend(". Use offset=".encode_utf16());
    out.extend_from_slice(next);
    out.extend(" to continue.)".encode_utf16());
    WireText(out)
}
pub(super) fn more(offset: &[u16], end: &[u16], total: &[u16], next: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("(Showing lines ".encode_utf16());
    out.extend_from_slice(offset);
    out.extend("-".encode_utf16());
    out.extend_from_slice(end);
    out.extend(" of ".encode_utf16());
    out.extend_from_slice(total);
    out.extend(". Use offset=".encode_utf16());
    out.extend_from_slice(next);
    out.extend(" to continue.)".encode_utf16());
    WireText(out)
}
pub(super) fn end_of_file(total: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("(End of file - total ".encode_utf16());
    out.extend_from_slice(total);
    out.extend(" lines)".encode_utf16());
    WireText(out)
}
pub(super) fn with_footer(lines: &[u16], footer: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend_from_slice(lines);
    out.extend("\u{a}\u{a}".encode_utf16());
    out.extend_from_slice(footer);
    WireText(out)
}
pub(super) fn numbered(number: &[u16], text: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend_from_slice(number);
    out.extend(": ".encode_utf16());
    out.extend_from_slice(text);
    WireText(out)
}
pub(super) fn envelope(path: &[u16], body: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("<path>".encode_utf16());
    out.extend_from_slice(path);
    out.extend("</path>\u{a}<type>file</type>\u{a}<content>\u{a}".encode_utf16());
    out.extend_from_slice(body);
    out.extend("\u{a}</content>".encode_utf16());
    WireText(out)
}
pub(super) fn missing(path: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("cannot read \"".encode_utf16());
    out.extend_from_slice(path);
    out.extend("\": not found".encode_utf16());
    WireText(out)
}
pub(super) fn non_file(path: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("cannot read \"".encode_utf16());
    out.extend_from_slice(path);
    out.extend("\": not a regular file".encode_utf16());
    WireText(out)
}
pub const CODE_HIGHLIGHT_EXTENSIONS: &[&str] = &["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs", "sh", "bash", "zsh", "fish", "json", "jsonc", "jsonl", "ndjson", "ipynb", "csv", "py", "pyw", "pyi", "rb", "rake", "gemspec", "go", "rs", "java", "c", "h", "cc", "cpp", "cxx", "hh", "hpp", "hxx", "cs", "kt", "kts", "swift", "php", "yaml", "yml", "toml", "ini", "conf", "cfg", "properties", "env", "log", "diff", "patch", "http", "md", "markdown", "mdx", "rst", "tex", "sty", "cls", "bib", "adoc", "html", "htm", "xhtml", "css", "scss", "less", "sql", "xml", "xsd", "xsl", "xslt", "plist", "svg", "lua", "bat", "cmd", "ps1", "psm1", "psd1", "r", "jl", "dart", "scala", "clj", "cljs", "edn", "erl", "hrl", "ex", "exs", "hs", "fs", "fsi", "fsx", "vb", "pl", "pm", "v", "sv", "svh", "graphql", "gql", "proto", "tf", "tfvars", "hcl", "nix", "vue", "svelte", "makefile", "mk", "cmake", "gradle", "groovy"];
pub(super) fn language_entry(extension: &str) -> Option<(&'static str, &'static str)> {
    match extension {
        "ts" => Some(("typescript", "ts")),
        "tsx" => Some(("typescript", "tsx")),
        "mts" => Some(("typescript", "ts")),
        "cts" => Some(("typescript", "ts")),
        "js" => Some(("javascript", "js")),
        "jsx" => Some(("javascript", "jsx")),
        "mjs" => Some(("javascript", "js")),
        "cjs" => Some(("javascript", "js")),
        "sh" => Some(("shellscript", "sh")),
        "bash" => Some(("shellscript", "sh")),
        "zsh" => Some(("shellscript", "sh")),
        "fish" => Some(("fish", "fish")),
        "json" => Some(("json", "json")),
        "jsonc" => Some(("json", "json")),
        "jsonl" => Some(("json", "json")),
        "ndjson" => Some(("json", "json")),
        "ipynb" => Some(("json", "json")),
        "csv" => Some(("csv", "csv")),
        "py" => Some(("python", "py")),
        "pyw" => Some(("python", "py")),
        "pyi" => Some(("python", "py")),
        "rb" => Some(("ruby", "rb")),
        "rake" => Some(("ruby", "rb")),
        "gemspec" => Some(("ruby", "rb")),
        "go" => Some(("go", "go")),
        "rs" => Some(("rust", "rs")),
        "java" => Some(("java", "java")),
        "c" => Some(("c", "c")),
        "h" => Some(("c", "c")),
        "cc" => Some(("cpp", "cpp")),
        "cpp" => Some(("cpp", "cpp")),
        "cxx" => Some(("cpp", "cpp")),
        "hh" => Some(("cpp", "cpp")),
        "hpp" => Some(("cpp", "cpp")),
        "hxx" => Some(("cpp", "cpp")),
        "cs" => Some(("csharp", "cs")),
        "kt" => Some(("kotlin", "kotlin")),
        "kts" => Some(("kotlin", "kotlin")),
        "swift" => Some(("swift", "swift")),
        "php" => Some(("php", "php")),
        "yaml" => Some(("yaml", "yaml")),
        "yml" => Some(("yaml", "yaml")),
        "toml" => Some(("toml", "toml")),
        "ini" => Some(("ini", "ini")),
        "conf" => Some(("ini", "ini")),
        "cfg" => Some(("ini", "ini")),
        "properties" => Some(("ini", "ini")),
        "env" => Some(("dotenv", "env")),
        "log" => Some(("log", "log")),
        "diff" => Some(("diff", "diff")),
        "patch" => Some(("diff", "diff")),
        "http" => Some(("http", "http")),
        "md" => Some(("markdown", "md")),
        "markdown" => Some(("markdown", "md")),
        "mdx" => Some(("mdx", "mdx")),
        "rst" => Some(("rst", "rst")),
        "tex" => Some(("latex", "tex")),
        "sty" => Some(("latex", "tex")),
        "cls" => Some(("latex", "tex")),
        "bib" => Some(("bibtex", "bib")),
        "adoc" => Some(("asciidoc", "adoc")),
        "html" => Some(("html", "html")),
        "htm" => Some(("html", "html")),
        "xhtml" => Some(("html", "html")),
        "css" => Some(("css", "css")),
        "scss" => Some(("scss", "scss")),
        "less" => Some(("less", "less")),
        "sql" => Some(("sql", "sql")),
        "xml" => Some(("xml", "xml")),
        "xsd" => Some(("xml", "xml")),
        "xsl" => Some(("xml", "xml")),
        "xslt" => Some(("xml", "xml")),
        "plist" => Some(("xml", "xml")),
        "svg" => Some(("xml", "xml")),
        "lua" => Some(("lua", "lua")),
        "bat" => Some(("bat", "bat")),
        "cmd" => Some(("bat", "bat")),
        "ps1" => Some(("powershell", "ps1")),
        "psm1" => Some(("powershell", "ps1")),
        "psd1" => Some(("powershell", "ps1")),
        "r" => Some(("r", "r")),
        "jl" => Some(("julia", "jl")),
        "dart" => Some(("dart", "dart")),
        "scala" => Some(("scala", "scala")),
        "clj" => Some(("clojure", "clj")),
        "cljs" => Some(("clojure", "clj")),
        "edn" => Some(("clojure", "clj")),
        "erl" => Some(("erlang", "erl")),
        "hrl" => Some(("erlang", "erl")),
        "ex" => Some(("elixir", "ex")),
        "exs" => Some(("elixir", "ex")),
        "hs" => Some(("haskell", "hs")),
        "fs" => Some(("fsharp", "fs")),
        "fsi" => Some(("fsharp", "fs")),
        "fsx" => Some(("fsharp", "fs")),
        "vb" => Some(("vb", "vb")),
        "pl" => Some(("perl", "pl")),
        "pm" => Some(("perl", "pl")),
        "v" => Some(("verilog", "v")),
        "sv" => Some(("system-verilog", "sv")),
        "svh" => Some(("system-verilog", "sv")),
        "graphql" => Some(("graphql", "graphql")),
        "gql" => Some(("graphql", "graphql")),
        "proto" => Some(("proto", "proto")),
        "tf" => Some(("hcl", "tf")),
        "tfvars" => Some(("hcl", "tfvars")),
        "hcl" => Some(("hcl", "hcl")),
        "nix" => Some(("nix", "nix")),
        "vue" => Some(("vue", "vue")),
        "svelte" => Some(("svelte", "svelte")),
        "makefile" => Some(("make", "make")),
        "mk" => Some(("make", "make")),
        "cmake" => Some(("cmake", "cmake")),
        "gradle" => Some(("groovy", "gradle")),
        "groovy" => Some(("groovy", "groovy")),
        _ => None,
    }
}
pub(super) const ARG_ERROR_CODE: &str = "INVALID_ARGS";
pub(super) const ARG_ERROR_NAME: &str = "ToolArgsError";
pub(super) fn args_error(issues: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("invalid arguments: ".encode_utf16());
    out.extend_from_slice(issues);
    WireText(out)
}
pub use crate::wire_records::port_read_render_35564b8c10dd::{T_FileTextLine as Line,T_ReadWindow as ReadWindow,T_WindowResult as Window,T_FileReadOutcome as FileReadOutcome,T_FsReadMeta as ReadMeta};
pub use crate::wire_records::port_read_636fe6392dd5::T_ReadToolCaps as Caps;
