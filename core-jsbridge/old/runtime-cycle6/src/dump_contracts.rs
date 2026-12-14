// Generated from the pinned launcher and YAML core schema.
// Copyright Eemeli Aro <eemeli@gmail.com>
//
// Permission to use, copy, modify, and/or distribute this software for any purpose
// with or without fee is hereby granted, provided that the above copyright notice
// and this permission notice appear in all copies.
//
// THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH
// REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND
// FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT,
// INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS
// OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
// TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
// THIS SOFTWARE.
pub(super) const TELEMETRY_ROW_ID: &str = "session-telemetry-otel";
pub(super) fn telemetry_patch(disabled: Option<&std::ffi::OsStr>, has_row: bool) -> Option<serde_json::Map<String, serde_json::Value>> {
    use serde_json::{Map, Value};
    if disabled.is_none_or(std::ffi::OsStr::is_empty) || !has_row { return None; }
    Some(Map::from_iter([
        ("id".into(), Value::from(TELEMETRY_ROW_ID)),
        ("disabled".into(), Value::Bool(true)),
    ]))
}
pub(super) const ROOT_HELP: &str = "Usage: dsh [--profile] <name> [options] [app-args...]\n       dsh plugin --profile <name> <pnpm-args...>\n\ndsh: boot a DeepSeek Harness profile — an ordered stack of plugin-bundle patch\nlayers under your own overrides.\n\nArguments:\n  args                           arguments for the booted profile's app (see:\n                                 dsh --profile <name> --help)\n\nOptions:\n  -V, --version                  output the version number\n  --profile <name>               the profile under $DSH_HOME/profiles to boot\n  --from-default-profile <name>  replace a custom profile with a fresh copy of a\n                                 shipped profile template\n  --patch <path>                 extra patch-list overlay applied after the\n                                 profile layer (repeatable)\n  --dump-config                  print the composed profile tree and exit\n  --dump-config-schema           print JSON Schema for profile entries and\n                                 patches without mounting\n  --dump-default-config          print the profile tree without its user layer\n                                 or --patch overlays and exit\n\nExamples:\n  dsh web                                   boot the web profile (same as: dsh --profile web)\n  dsh rescue --from-default-profile web\n                                            recreate rescue from the shipped web template, then boot it\n  dsh headless \"run the tests\"              answer one task, print the result, and exit\n  dsh tui --patch ./extra.yml               boot a custom profile with one extra overlay\n  dsh tui --resume <session>                arguments after the launcher flags reach the app\n  dsh web --help                            the web app's own flags and help\n  dsh plugin --profile tui add <package>    install a plugin into the tui profile\n\n";
pub(super) const PLUGIN_HELP: &str = "Usage: dsh plugin [options] [args...]\n\nmanage a profile's plugins by forwarding the remaining arguments to pnpm in the\nprofile directory\n\nArguments:\n  args              pnpm arguments, forwarded verbatim (add <pkg>, remove <pkg>,\n                    why <pkg>, ...)\n\nOptions:\n  --profile <name>  the profile whose plugins to manage (initialized on first\n                    use)\n  -h, --help        show this help\n";
pub(super) const PROFILE_ROOT_CONFIG: &str = "# dsh profile root — an empty entry list. The tree is composed as patches:\n# each bundle in package.json's dsh.profile.bundles, then cordis.patch.yml, then any\n# --patch overlays. Edit cordis.patch.yml, not this file.\n[]\n";
pub(super) const PROFILE_ROOT_FILENAME: &str = "cordis.yml";
pub(super) const PROFILE_PATCH_FILENAME: &str = "cordis.patch.yml";
pub(super) const LINK_PROJECTION_DIR: &str = ".dsh-module-fallback";
pub(super) const ROOT_OPTIONS: &[(&str, &str, bool)] = &[
    ("--profile", "--profile <name>", true),
    ("--from-default-profile", "--from-default-profile <name>", true),
    ("--patch", "--patch <path>", true),
    ("--dump-config", "--dump-config", false),
    ("--dump-config-schema", "--dump-config-schema", false),
    ("--dump-default-config", "--dump-default-config", false),
];
pub(super) static YAML_TYPED: std::sync::LazyLock<regex::RegexSet> = std::sync::LazyLock::new(|| regex::RegexSet::new([
    r#"^(?:~|[Nn]ull|NULL)?$"#,
    r#"^(?:[Tt]rue|TRUE|[Ff]alse|FALSE)$"#,
    r#"^0o[0-7]+$"#,
    r#"^[-+]?[0-9]+$"#,
    r#"^0x[0-9a-fA-F]+$"#,
    r#"^(?:[-+]?\.(?:inf|Inf|INF)|\.nan|\.NaN|\.NAN)$"#,
    r#"^[-+]?(?:\.[0-9]+|[0-9]+(?:\.[0-9]*)?)[eE][-+]?[0-9]+$"#,
    r#"^[-+]?(?:\.[0-9]+|[0-9]+\.[0-9]*)$"#,
]).expect("YAML core scalar grammar"));
pub(super) fn yaml_scalar_tag(text: &str) -> Option<&'static str> {
    const TAGS: &[&str] = &["null", "bool", "int", "int", "int", "float", "float", "float"];
    YAML_TYPED.matches(text).into_iter().next().map(|index| TAGS[index])
}
