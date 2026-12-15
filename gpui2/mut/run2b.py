#!/usr/bin/env python3
"""gpui2b mutants: apply one, run its test, restore the file byte for byte (compared with the bytes read before)."""
import subprocess, sys, os
CRATE = os.path.expanduser('~/factory/dsh-rust-port-checks/gpui2/work/desktop-gpui')
Q = os.path.expanduser('~/factory/dsh-rust-port-checks/integrator/cargo-q.sh')
M = {
 'N1': ('src/model/deep_link.rs', 'if OPEN_LINKS.contains(&url) {', 'if url.starts_with("dsh://open") {', ['--lib', 'only_the_open_link_focuses']),
 'N2': ('src/model/deep_link.rs', '    if windows.mandatory {\n        return FocusTarget::Mandatory;', '    if false {\n        return FocusTarget::Mandatory;', ['--lib', 'focus_prefers_mandatory']),
 'N3': ('src/model/tray.rs', 'if self.disposed || response != Some(0) {', 'if response != Some(0) {', ['--lib', 'an_answer_after_shutdown']),
 'N4': ('src/model/tray.rs', '        if self.pending {\n            return CloseStep::FocusNotice;\n        }\n', '', ['--lib', 'the_first_hide_asks_once']),
 'N5': ('src/model/welcome.rs', 'if !printable || assignment || quoted {', 'if !printable || quoted {', ['--lib', 'key_rules_follow_save_key']),
 'N6': ('src/model/welcome.rs', 'if self.page == Page::Key || (attempt.is_none()', 'if (attempt.is_none()', ['--lib', 'account_snapshots_do_not_leave']),
 'N7': ('src/model/welcome.rs', 'self.busy || js_trim(&self.draft).is_empty()', 'self.busy', ['--lib', 'the_pages_match_the_original']),
 'N8': ('src/model/update.rs', 'if network_failure(state.message.as_deref().unwrap_or("")) {', 'if false {', ['--lib', 'failure_kinds_follow']),
 'N9': ('src/model/update.rs', '(!authentication_required && (primary.is_some() || !fallback))', '(!authentication_required && !fallback)', ['--lib', 'the_mandatory_screen_follows_render']),
 'N10': ('src/model/update.rs', 'Some(version) if manual => AfterCheck::Offer {', 'Some(version) if !manual => AfterCheck::Offer {', ['--lib', 'the_prompt_checks_offers']),
 'N11': ('src/update/policy.rs', 'Err(error) => PolicyState { checking: false, error: Some(error), ..previous.clone() },', 'Err(error) => PolicyState { checking: false, error: Some(error), ..PolicyState::default() },', ['--lib', 'a_failure_keeps_a_known_block']),
 'N12': ('src/update/feed.rs', '        .is_le()\n', '        .is_lt()\n', ['--lib', 'only_a_newer_admitted']),
 'N13': ('src/ui/updates.rs', '    if let Some(check) = feed_check(cx) {\n        check.detach();\n    }', '    let _ = feed_check(cx);', ['--test', 'flows_headless', 'the_update_prompt']),
 'N14': ('src/ui/app.rs', '        if let Some(welcome) = welcome {\n            welcome.update(cx, |_, window, _| window.remove_window()).ok();\n        }\n', '        let _ = welcome;\n', ['--test', 'flows_headless', 'a_fresh_profile']),
 'N15': ('src/ui/app.rs', '    if route == Route::Focus {\n        focus_primary(cx);', '    if route == route {\n        focus_primary(cx);', ['--test', 'flows_headless', 'links_and_later']),
 'N16': ('src/update/policy.rs', 'url.query_pairs_mut().append_pair("scenario", scenario);', 'url.query_pairs_mut().append_pair("scenario", "startup");', ['--test', 'flows_headless', 'the_mandatory_screen']),
 'N17': ('src/update/mod.rs', 'raw.map(|raw| policy::Config::resolve(&raw, debug)).transpose()', 'raw.map(|raw| policy::Config::resolve(&raw, true)).transpose()', ['--lib', 'the_policy_comes_from']),
 'N18': ('src/ui/welcome.rs', '                        if ok {\n                            this.key.update(cx, |key, cx| key.clear(window, cx));\n                            crate::ui::app::enter_workspace(cx);\n                        }', '                        if ok {\n                            this.key.update(cx, |key, cx| key.clear(window, cx));\n                        }', ['--test', 'flows_headless', 'a_fresh_profile']),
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
