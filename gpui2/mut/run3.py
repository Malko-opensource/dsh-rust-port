#!/usr/bin/env python3
"""gpui3 mutants: apply one, run its test, restore the file byte for byte (compared with the bytes read before)."""
import subprocess, sys, os
CRATE = os.path.expanduser('~/factory/dsh-rust-port-checks/gpui2/work/desktop-gpui')
Q = os.path.expanduser('~/factory/dsh-rust-port-checks/integrator/cargo-q.sh')
M = {
 'G1': ('src/model/transcript.rs', 'self.echoes.retain(|echo| echo.request_id != rpc);', '', ['--lib', 'a_streamed_reply_folds']),
 'G2': ('src/model/transcript.rs', 'if self.live.as_ref().is_some_and(|live| live.turn == turn && live.step == step) {\n                    self.live = None;', 'if false {\n                    self.live = None;', ['--lib', 'a_streamed_reply_folds']),
 'G3': ('src/model/transcript.rs', 'Some("aborted") => Some(Notice::Stopped),', 'Some("aborted") => None,', ['--lib', 'unfinished_turns']),
 'G4': ('src/model/transcript.rs', 'if source["kind"] != "user" {', 'if source["kind"] == "system" {', ['--lib', 'a_streamed_reply_folds']),
 'G5': ('src/model/transcript.rs', 'if seq <= self.cursor {', 'if seq < self.cursor {', ['--lib', 'a_streamed_reply_folds']),
 'G6': ('src/model/tool_card.rs', '== Some("interrupted");', '== Some("interrupted-x");', ['--lib', 'state_machine']),
 'G7': ('src/model/tool_card.rs', '    match args.string("description") {', '    match args.string("command") {', ['--lib', 'summaries']),
 'G8': ('src/model/tool_card.rs', 'Some((path, true)) if !path.is_empty() => {', 'Some((path, _)) if !path.is_empty() => {', ['--lib', 'streamed_arguments']),
 'G9': ('src/model/tool_card.rs', 'let prefix = if title == GENERIC_TITLE { tool } else { "" };', 'let prefix = "";', ['--lib', 'summaries']),
 'G10': ('src/model/markdown.rs', 'let hard = plain.ends_with("  ");', 'let hard = false;', ['--lib', 'breaks_and_autolinks']),
 'G11': ('src/model/markdown.rs', "if ch == '_' && text[..at].chars().next_back().is_some_and(char::is_alphanumeric) {", "if false {", ['--lib', 'inline_styles_nest']),
 'G12': ('src/model/markdown.rs', 'Block::Rule => String::new(),', 'Block::Rule => "---".into(),', ['--lib', 'plain_text_projects_tables']),
 'G13': ('src/model/markdown.rs', '            .filter(|text| !text.is_empty())\n            .collect::<Vec<_>>()\n            .join("\\n"),\n        Block::Quote', '            .filter(|text| !text.is_empty())\n            .collect::<Vec<_>>()\n            .join(" "),\n        Block::Quote', ['--lib', 'plain_text_projects_the_document']),
 'G14': ('src/model/scroll_follow.rs', '(metrics.floor - metrics.top).abs() <= self.threshold', '(metrics.floor - metrics.top).abs() < self.threshold - 1.0', ['--lib', 'scroll_follow']),
 'G15': ('src/model/composer.rs', 'if self.phase != Phase::Plain || draft.trim().is_empty() {', 'if self.phase != Phase::Plain {', ['--lib', 'empty_drafts']),
 'G16': ('src/model/composer.rs', 'let primary_stops = facts.running && !facts.sending && (facts.empty || facts.blocked);', 'let primary_stops = facts.running && !facts.sending && facts.empty;', ['--lib', 'primary_action_follows']),
 'G17': ('src/model/composer.rs', 'if self.phase != Phase::Sending(attempt.clone()) {', 'if !self.sending() {', ['--lib', 'a_released_attempt']),
 'G18': ('src/model/approval.rs', '            Some(pending) if !pending.answered => {', '            Some(pending) => {', ['--lib', 'one_card_per_session']),
 'G19': ('src/model/approval.rs', '.and_then(|text| resolve_text(text, chain))\n            .or_else(|| self.reason.clone())', '.and(self.reason.clone())\n            .or_else(|| self.reason.clone())', ['--lib', 'titles']),
 'G20': ('src/host.rs', '                            desk.withdraw(key);\n', '', ['--test', 'conversation_headless', 'escape_rejects_and_stop']),
 'G21': ('src/host.rs', 'Ok(Answer::Rejected) => Ok(ApprovalOutcome::Rejected),', 'Ok(Answer::Rejected) => Ok(ApprovalOutcome::AllowedOnce),', ['--test', 'conversation_headless', 'escape_rejects_and_stop']),
 'G22': ('src/ui/conversation.rs', 'Effect::CommitDraft => this.composer.update(cx, |input, cx| input.clear(window, cx)),', 'Effect::CommitDraft => {}', ['--test', 'conversation_headless', 'a_typed_prompt']),
 'G23': ('src/ui/conversation.rs', '                if !self.transcript.running {\n                    self.stopping = false;\n                }', '', ['--test', 'conversation_headless', 'escape_rejects_and_stop']),
 'G24': ('src/ui/conversation.rs', '            if current.is_some() && self.composer.focus_handle(cx).is_focused(window) {', '            if false {', ['--test', 'conversation_headless', 'a_tool_call_waits']),
 'G25': ('src/ui/conversation.rs', 'KeyBinding::new("escape", RejectApproval, Some("ApprovalCard")),', 'KeyBinding::new("escape", RejectApproval, Some("Nowhere")),', ['--test', 'conversation_headless', 'escape_rejects_and_stop']),
 'G26': ('src/ui/text_input.rs', '        if self.multiline {\n            self.replace_text_in_range(None, "\\n", window, cx);', '        if !self.multiline {\n            self.replace_text_in_range(None, "\\n", window, cx);', ['--test', 'conversation_headless', 'a_typed_prompt']),
 'G27': ('src/ui/shell.rs', 'ApprovalEvent::Asked(request) => approvals.desk.push(request),', 'ApprovalEvent::Asked(_) => {}', ['--test', 'conversation_headless', 'a_tool_call_waits']),
 'G28': ('src/loopback.rs', 'if said.contains("#think") {', 'if said.contains("#nothink") {', ['--lib', 'scripts_tool_steps']),
 'G29': ('src/host.rs', '        for asked in waiting {\n            let _ = sender.send(ApprovalEvent::Asked(asked));\n        }', '        let _ = waiting;', ['--test', 'conversation_headless', 'a_new_listener_sees']),
 'G30': ('src/loopback.rs', 'let id = format!("call-{}", earlier + 1);', 'let id = format!("call-{}", 1 + 0 * earlier);', ['--lib', 'scripts_tool_steps']),
 'G31': ('src/host.rs', '() = window.closed() => continue,', '() = async { let _ = &window; std::future::pending::<()>().await } => continue,', ['--test', 'conversation_headless', 'a_closed_window_delegates']),
 'G32': ('src/host.rs', 'if self.approvals.generation.load(Ordering::Relaxed) != generation {', 'if false && self.approvals.generation.load(Ordering::Relaxed) != generation {', ['--test', 'conversation_headless', 'a_new_listener_sees']),
 'G33': ('src/ui/shell.rs', 'self.approvals.update(cx, |approvals, _| approvals.generation = listener.generation);', 'let _ = &listener.generation;', ['--test', 'conversation_headless', 'a_tool_call_waits']),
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
