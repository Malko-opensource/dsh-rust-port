#!/usr/bin/env python3
"""gpui-syntect mutants: apply one, run its test, restore the file byte for byte (compared with the bytes read before)."""
import subprocess, sys, os
CRATE = os.path.expanduser('~/factory/dsh-rust-port-checks/gpui2/work/desktop-gpui')
Q = os.path.expanduser('~/factory/dsh-rust-port-checks/integrator/cargo-q.sh')
M = {
 'S1': ('src/model/highlight.rs', '("jsx", "typescript")', '("jsx", "javascript")', ['--lib', 'hints_resolve_through_the_alias_table']),
 'S2': ('src/model/highlight.rs', 'let hint = hint.to_lowercase();', 'let hint = hint.to_owned();', ['--lib', 'hints_resolve_through_the_alias_table']),
 'S3': ('src/model/highlight.rs', '"shellscript" => "Bourne Again Shell (bash)",', '"shellscript" => "Shell-Unix-Generic",', ['--lib', 'hints_resolve_through_the_alias_table']),
 'S4': ('src/model/highlight.rs', 'Some(grammar) => set.find_syntax_by_name(syntax_name(grammar)?),', 'Some(grammar) => syntax_name(grammar).and_then(|name| set.find_syntax_by_name(name)).or_else(|| set.find_syntax_by_token(hint)),', ['--lib', 'hints_resolve_through_the_alias_table']),
 'S5': ('src/model/highlight.rs', 'None => set.find_syntax_by_token(hint),', 'None => None,', ['--lib', 'hints_resolve_through_the_alias_table']),
 'S6': ('src/model/highlight.rs', '(found.name != "Plain Text").then_some(found)', 'Some(found)', ['--lib', 'hints_resolve_through_the_alias_table']),
 'S7': ('src/model/highlight.rs', "ch.is_ascii_alphanumeric() || ch == '_' || ch == '-'", "ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '+'", ['--lib', 'fence_words_are_cut_like_the_original']),
 'S8': ('src/model/highlight.rs', '(end > 0).then(|| &info_word[..end])', 'Some(&info_word[..end])', ['--lib', 'fence_words_are_cut_like_the_original']),
 'S9': ('src/model/highlight.rs', '"css" | "scss" | "less" => "CSS",', '"css" => "CSS",', ['--lib', 'hints_resolve_through_the_alias_table']),
 'S10': ('src/model/highlight.rs', '("meta.structure.dictionary.key.json string.quoted.double.json", Some(Keyword), 0),', '', ['--lib', 'python_and_json_spans']),
 'S11': ('src/model/highlight.rs', 'if !text.starts_with(self.prefix.as_str()) {', 'if false {', ['--lib', 'streaming_matches_a_single_pass']),
 'S12': ('src/model/highlight.rs', 'if line.trim_end_matches([\'\\n\', \'\\r\']).len() >= MAX_LINE_LENGTH {', 'if line.len() > 10 * MAX_LINE_LENGTH {', ['--lib', 'long_lines_stay_plain']),
 'S13': ('src/model/markdown.rs', '.and_then(super::highlight::fence_language)', '', ['--lib', 'markdown::tests']),
 'S14': ('src/ui/conversation.rs', '        conversation.follow_highlights(cx);\n', '', ['--test', 'conversation_headless', 'fenced_code_renders']),
 'S15': ('src/ui/markdown_view.rs', 'color: token.class.map(|class| gpui::rgb(palette.color(class)).into()),', 'color: None,', ['--test', 'conversation_headless', 'fenced_code_renders']),
 'S16': ('src/model/highlight.rs', '"typescript" => "JavaScript",', '"typescript" => "Java",', ['--lib', 'hints_resolve_through_the_alias_table']),
'S17': ('src/model/highlight.rs', '        if store.pending.len() > CAPACITY {\n            let oldest', '        if store.pending.len() > 100 * CAPACITY {\n            let oldest', ['--lib', 'waiting_requests_are_bounded']),
 'S18': ('src/model/highlight.rs', 'let found = if newest { pending.iter().max_by_key(asked) }', 'let found = if newest { pending.iter().min_by_key(asked) }', ['--lib', 'the_newest_ask_goes_first']),
 'S19': ('src/model/highlight.rs', 'let newest = asked_first(&store.pending, true);', 'let newest = asked_first(&store.pending, false);', ['--lib', 'highlight::tests']),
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
