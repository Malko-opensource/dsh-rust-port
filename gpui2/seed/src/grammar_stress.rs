//! `grammar-stress SRC_DIR` (farm-only): parse every file under bat's syntax
//! test sources for the vendored languages with the packed set; count lines
//! the grammar fails on and time each file (hang check).
use desktop_gpui::model::highlight::syntaxes;
use std::time::Instant;
use syntect::parsing::{ParseState, ScopeStack};

const LANGS: &[(&str, &str)] = &[
    ("Kotlin", "Kotlin"), ("Swift", "Swift"), ("TOML", "TOML"), ("Fish", "Fish"), ("DotENV", "DotENV"),
    ("Log", "log"), ("CSV", "Separated Values"), ("http-request-response", "HTTP Request and Response"),
    ("AsciiDoc", "AsciiDoc (Asciidoctor)"), ("Julia", "Julia"), ("Dart", "Dart"), ("Elixir", "Elixir"),
    ("SystemVerilog", "SystemVerilog"), ("Verilog", "SystemVerilog"), ("GraphQL", "GraphQL"),
    ("Protocol Buffer", "Protocol Buffer"), ("Terraform", "Terraform"), ("nix", "Nix"), ("Vue", "Vue Component"),
    ("Svelte", "Svelte"), ("CMake", "CMake"),
];

fn main() {
    // A timeout or failed capture prints its reason and exits 1: a panic
    // inside the AppKit run loop would abort (SIGABRT) and raise the macOS
    // crash dialog in front of the user.
    std::panic::set_hook(Box::new(|info| {
        eprintln!("FAILED: {info}");
        std::process::exit(1);
    }));
    let root = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    let set = syntaxes();
    for (dir, name) in LANGS {
        let syntax = set.find_syntax_by_name(name).unwrap_or_else(|| panic!("{name}"));
        for entry in std::fs::read_dir(root.join(dir)).unwrap() {
            let path = entry.unwrap().path();
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let mut state = ParseState::new(syntax);
            let mut stack = ScopeStack::new();
            let (mut lines, mut errors, mut first) = (0, 0, None);
            let start = Instant::now();
            for line in text.split_inclusive('\n') {
                lines += 1;
                match state.parse_line(line, set) {
                    Ok(ops) => { for (_, op) in ops { let _ = stack.apply(&op); } }
                    Err(error) => { errors += 1; if first.is_none() { first = Some(format!("line {lines}: {error}")); } state = ParseState::new(syntax); }
                }
            }
            println!("{dir:>22} {:<40} lines {lines:>5} errors {errors} {:>6.1} ms {}", path.file_name().unwrap().to_string_lossy(), start.elapsed().as_secs_f64() * 1e3, first.unwrap_or_default());
        }
    }
}
