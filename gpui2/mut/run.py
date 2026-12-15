#!/usr/bin/env python3
"""Apply one mutant, run its test, restore the file byte for byte (cmp)."""
import subprocess, sys, shutil, filecmp, os
CRATE = os.path.expanduser('~/factory/dsh-rust-port-checks/gpui2/work/desktop-gpui')
Q = os.path.expanduser('~/factory/dsh-rust-port-checks/integrator/cargo-q.sh')
M = {
 'M1': ('src/ui/app.rs', 'let closed = finished.await.unwrap_or_else(|_| Err("Desktop Host cleanup stopped".into()));', 'let closed: Result<(), String> = { drop(finished); Ok(()) };', ['--test', 'shell_headless', 'quit_closes']),
 'M2': ('src/model/sidebar.rs', 'if let Some(main) = main {\n            self.set_main_view(Some(&main));', 'if let Some(main) = main {\n            let _ = main;', ['--lib', 'live_list']),
 'M3': ('src/model/sidebar.rs', 'placeholders.into_iter().chain(leading).chain(rest)', 'leading.into_iter().chain(placeholders).chain(rest)', ['--lib', 'current_new_session']),
 'M4': ('src/model/picker.rs', 'state.add_only || snapshot.phase == Phase::Ready', 'true', ['--lib', 'an_empty_settled']),
 'M5': ('src/model/dock.rs', 'removed.saturating_sub(1).min(remaining.len() - 1)', 'removed.min(remaining.len() - 1)', ['--lib', 'closing_a_middle']),
 'M6': ('src/model/settings.rs', 'rows.sort_by_key(|row| row.order);', 'rows.sort_by(|a, b| a.label.cmp(&b.label));', ['--lib', 'the_ledger_projects']),
 'M7': ('src/ui/shell.rs', 'window.focus(&self.focus, cx);\n                let answer', 'let answer', ['--test', 'shell_headless', 'the_workspace_picker']),
 'M8': ('src/platform/single_instance.rs', 'stream.write_all(encode(args).as_bytes())?;', 'let _ = &mut stream;', ['--lib', 'a_second_launch']),
 'M9': ('src/model/sidebar.rs', 'for frame in replay {', 'for frame in replay.into_iter().take(0) {', ['--lib', 'events_during_a_pull']),
 'M11': ('src/model/quit.rs', 'self.phase = Phase::Idle;\n        Step::Restore\n    }\n\n    /// The Backend finished', 'self.phase = Phase::Done;\n        Step::QuitApp\n    }\n\n    /// The Backend finished', ['--lib', 'a_close_that_cannot_start']),
 'M12': ('src/platform/single_instance.rs', 'let data = &std::fs::canonicalize(data)?;', 'let data = data;', ['--lib', 'a_silent_client']),
 'M13': ('src/model/quit.rs', 'CloseOutcome::NotStarted(_) => self.close_failed(),', 'CloseOutcome::NotStarted(_) => self.backend_closed(),', ['--lib', 'a_close_that_ran_and_failed']),
 'M14': ('src/platform/single_instance.rs', "reader.read_line(&mut line).is_ok() && line.ends_with('\\n')", 'reader.read_line(&mut line).is_ok()', ['--lib', 'activation_lines_round_trip']),
 'M10': ('src/model/quit.rs', 'pub fn backend_closed(&mut self) -> Step {\n        if self.phase != Phase::Closing {', 'pub fn backend_closed(&mut self) -> Step {\n        if false {', ['--lib', 'the_backend_closes_before']),
}
for name in sys.argv[1:] or M:
    path, old, new, test = M[name]
    full = os.path.join(CRATE, path); backup = full + '.mutorig'
    shutil.copyfile(full, backup)
    src = open(full).read(); assert src.count(old) == 1, (name, 'anchor')
    open(full, 'w').write(src.replace(old, new))
    try:
        kind, *rest = test
        args = [Q, 'test', '--offline', kind] + ([rest[0]] if kind == '--test' else []) + ['--', rest[-1]]
        r = subprocess.run(args, cwd=CRATE, capture_output=True, text=True, timeout=900)
        out = r.stdout + r.stderr
        verdict = 'CAUGHT' if r.returncode != 0 and 'error[' not in out else ('COMPILE-ERROR' if 'error[' in out else 'SURVIVED')
    finally:
        shutil.copyfile(backup, full); os.remove(backup)
        assert filecmp.cmp(full, full, shallow=False)
    print(name, verdict, flush=True)
