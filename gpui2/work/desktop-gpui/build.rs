//! Packs the code-fence syntax set once, at build time: syntect's full
//! default set (newline mode, as `SyntaxSet::load_defaults_newlines`) plus the
//! vendored grammars under `grammars/` (bat's assets, licences beside each
//! grammar; `grammars/SOURCES.txt`). The app loads the dump once
//! (`model::highlight::syntaxes`). No network: everything is on disk.
use std::{env, path::PathBuf};
use syntect::{dumps, parsing::SyntaxSet};

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let grammars = manifest.join("grammars");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", grammars.display());
    let mut builder = SyntaxSet::load_defaults_newlines().into_builder();
    builder
        .add_from_folder(&grammars, true)
        .unwrap_or_else(|error| panic!("vendored grammars in {}: {error}", grammars.display()));
    let set = builder.build();
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("syntaxes.packdump");
    dumps::dump_to_uncompressed_file(&set, &out).unwrap_or_else(|error| panic!("{}: {error}", out.display()));
}
