#!/usr/bin/env python3
"""gpui-grammars mutants: apply one, run its test, restore the file byte for byte (compared with the bytes read before)."""
import subprocess, sys, os
CRATE = os.path.expanduser('~/factory/dsh-rust-port-checks/gpui2/work/desktop-gpui')
Q = os.path.expanduser('~/factory/dsh-rust-port-checks/integrator/cargo-q.sh')
M = {
 'G1': ('src/model/highlight.rs', '        "kotlin" => "Kotlin",\n', '', ['--lib', 'vendored_languages_get_a_syntax_and_colours']),
 'G2': ('src/model/highlight.rs', '"verilog" | "system-verilog" => "SystemVerilog",', '"system-verilog" => "SystemVerilog",', ['--lib', 'vendored_languages_get_a_syntax_and_colours']),
 'G3': ('src/model/highlight.rs', '"csv" => "Separated Values",', '"csv" => "Comma Separated Values",', ['--lib', 'vendored_languages_get_a_syntax_and_colours']),
 'G4': ('src/model/highlight.rs', '        "log" => "log",\n', '', ['--lib', 'vendored_languages_get_a_syntax_and_colours']),
 'G5': ('src/model/highlight.rs', '        "dotenv" => "DotENV",\n', '', ['--lib', 'vendored_languages_get_a_syntax_and_colours']),
 'G6': ('src/model/highlight.rs', '        "hcl" => "Terraform",\n', '', ['--lib', 'vendored_languages_get_a_syntax_and_colours']),
 'G7': ('src/model/highlight.rs', '("env", "dotenv")', '("env", "ini")', ['--lib', 'vendored_languages_get_a_syntax_and_colours']),
 'G8': ('src/model/highlight.rs', '("gql", "graphql")', '("gql", "proto")', ['--lib', 'vendored_languages_get_a_syntax_and_colours']),
 'G9': ('src/model/highlight.rs', '"svelte" => "Svelte",', '"svelte" => "Vue Component",', ['--lib', 'vendored_languages_get_a_syntax_and_colours']),
 'G10': ('src/model/highlight.rs', '        "toml" => "TOML",\n', '        "toml" => "TOML",\n        "ini" => "TOML",\n', ['--lib', 'vendored_languages_get_a_syntax_and_colours']),
 'G11': ('src/model/highlight.rs', '        "nix" => "Nix",\n', '        "nix" => "Nix",\n        "powershell" => "PowerShell",\n', ['--lib', 'every_mapped_syntax_exists']),
 'G12': ('src/model/highlight.rs', 'syntect::dumps::from_uncompressed_data(PACKED_SYNTAXES).expect("packed syntax set")', 'SyntaxSet::load_defaults_newlines()', ['--lib', 'the_packed_set_is_the_full_default_set']),
 'G13': ('build.rs', '.add_from_folder(&grammars, true)', '.add_from_folder(grammars.join("CSV"), true)', ['--lib', 'the_packed_set_is_the_full_default_set']),
}
for name in sys.argv[1:] or M:
    path, old, new, test = M[name]
    full = os.path.join(CRATE, path)
    before = open(full, 'rb').read()
    src = before.decode(); assert src.count(old) == 1, (name, 'anchor')
    open(full, 'w').write(src.replace(old, new))
    try:
        kind, *rest = test
        args = [Q, 'test', '--offline', kind] + ([rest[0]] if kind == '--test' else []) + ['--', rest[-1]]
        r = subprocess.run(args, cwd=CRATE, capture_output=True, text=True, timeout=900)
        out = r.stdout + r.stderr
        ran = 'test result:' in out
        verdict = 'COMPILE-ERROR' if 'error[' in out else ('CAUGHT' if r.returncode != 0 and ran else ('SURVIVED' if ran else 'NO-RUN'))
    finally:
        open(full, 'wb').write(before)
        assert open(full, 'rb').read() == before
    print(name, verdict, flush=True)
