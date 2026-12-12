# Insert env-gated mutants (SHELL_MUTANT=n) into the shell sources; restore.py undoes it.
import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import os, shutil, sys
D=f'{FACTORY}/dsh-rust-port-checks/core-shell/runtime/src/plugins/shell/'
B=f'{FACTORY}/dsh-rust-port-checks/core-shell/mutation/backup/'
os.makedirs(B, exist_ok=True)
edits = {
 'mod.rs': [('pub mod shell;\n', 'pub mod shell;\n#[cfg(test)]\npub(crate) fn mutant(n: &str) -> bool { std::env::var("SHELL_MUTANT").as_deref() == Ok(n) }\n#[cfg(not(test))]\npub(crate) fn mutant(_: &str) -> bool { false }\n')],
 'subprocess.rs': [
  ('''        let launched = match &job {''', '''        let mut live = Some(live);
        if super::mutant("1") { live = None; }
        let launched = match &job {'''),
  ('''            live.push(ladder.clone());
            drop(live);''', '''            let mut live = live.unwrap_or_else(|| self.live.lock().unwrap());
            live.push(ladder.clone());
            drop(live);'''),
  ('''        if self.range_exited() && self.done.borrow().is_some() && self.owner.range_failure().is_none() {''', '''        if self.range_exited() && (super::mutant("2") || self.done.borrow().is_some()) && self.owner.range_failure().is_none() {'''),
  ('''                for closed in pumps {
                    let _ = closed.recv();
                }''', '''                for closed in pumps {
                    if super::mutant("3") { break; }
                    let _ = closed.recv();
                }'''),
  ('''        exit_code: Some(i64::from(code)),''', '''        exit_code: Some(if super::mutant("21") { i64::from(code as i32) } else { i64::from(code) }),'''),
  ('''    names.push(format!("{command}{separator}com"));''', '''    if !super::mutant("11") { names.push(format!("{command}{separator}com")); }'''),
 ],
 'collector.rs': [('''        if state.sealed {
            return;''', '''        if state.sealed && !super::mutant("4") {
            return;''')],
 'tool_jobs.rs': [('''                (Some(_), true) => None,
                (Some(held), false) => Some(held),''', '''                (Some(_), true) => None,
                (Some(_), false) if super::mutant("5") => None,
                (Some(held), false) => Some(held),'''),
  ('''        let delivery = shared.delivery.lock().unwrap();
        let read = shared.jobs.read(&id, Some(&owner))?;''', '''        let mut delivery = (!super::mutant("8")).then(|| shared.delivery.lock().unwrap());
        let read = shared.jobs.read(&id, Some(&owner))?;'''),
  ('''        let (mut body, mut job) = read_body(&read);
        let notice = {''', '''        let delivery = delivery.take().unwrap_or_else(|| shared.delivery.lock().unwrap());
        let (mut body, mut job) = read_body(&read);
        let notice = {'''),
  ('''        drop(delivery);
        match queued {''', '''        if !super::mutant("9") { drop(delivery); }
        match queued {'''),
  ('''                if !*input_signal.borrow() {
                    return Err(error);''', '''                if super::mutant("25") && *call.signal.borrow() {
                    return Err(ToolError::harness("AbortError", "ABORTED", error.message));
                }
                if !*input_signal.borrow() {
                    return Err(error);'''),
  ('''        if self.state.lock().unwrap().read_settled.remove(&id) {''', '''        if !super::mutant("12") && self.state.lock().unwrap().read_settled.remove(&id) {'''),
  ('''    fn finalize_content(&self, exec: &ToolExecution, outcome: &ToolOutcome) -> Option<Vec<Value>> {''', '''    fn finalize_content(&self, exec: &ToolExecution, outcome: &ToolOutcome) -> Option<Vec<Value>> {
        if super::mutant("15") { return None; }'''),
 ],
 'tool_support.rs': [
  ('''            self.info.as_ref().map(|(name, code)| ToolErrorInfo {''', '''            self.info.as_ref().filter(|_| !super::mutant("13")).map(|(name, code)| ToolErrorInfo {'''),
  ('''        if caller_aborted && self.cancellation && self.info.is_none() {''', '''        if caller_aborted && self.cancellation && self.info.is_none() && !super::mutant("22") {'''),
  ('''        ..ToolOutcome::success(vec![json!({"type": "text", "text": text})], value)''', '''        ..ToolOutcome::success(vec![json!({"type": "text", "text": text})], if super::mutant("14") { Value::Null } else { value })'''),
 ],
 'sandbox_exec.rs': [
  ('''                    if let Some(failure) = classify_runner_failure(
                        signed(result.exit_code),
                        &result.stderr.text,
                        &confined.runner_failure_rules,
                    ) {''', '''                    if let Some(failure) = classify_runner_failure(
                        signed(result.exit_code),
                        &result.stderr.text,
                        &confined.runner_failure_rules,
                    ).filter(|_| !super::mutant("16")) {'''),
  ('''                    if let Some(reason) = caller.as_ref().and_then(|signal| signal.reason()) {''', '''                    if let Some(reason) = caller.as_ref().and_then(|signal| signal.reason()).filter(|_| !super::mutant("17")) {'''),
  ('''                    denied: !runner_failed
                        && matches_signature(''', '''                    denied: !super::mutant("18") && !runner_failed
                        && matches_signature('''),
  ('''        if mode == SandboxMode::DangerFullAccess {''', '''        if mode == SandboxMode::DangerFullAccess && !super::mutant("19") {'''),
  ('''                    if let Some(reason) = signal.reason() {''', '''                    if let Some(reason) = signal.reason().filter(|_| !super::mutant("20")) {'''),
 ],
 'tool_bash.rs': [
  ('''            ToolError::cancellation(rejection_message(rejection))''', '''            if super::mutant("24") { ToolError::plain(rejection_message(rejection)) } else { ToolError::cancellation(rejection_message(rejection)) }'''),
 ],
 'tool_persistent.rs': [
  ('''        let turn = queue.lock().await;''', '''        let turn = if super::mutant("26") { None } else { Some(queue.lock().await) };'''),
  ('''                Err(error) => {
                    self.reset(owner, &dialect.reason("send failed")).await?;''', '''                Err(error) => {
                    if !super::mutant("27") { self.reset(owner, &dialect.reason("send failed")).await?; }'''),
  ('''                    if upstream.reason().as_ref() == Some(&reason) {''', '''                    if !super::mutant("28") && upstream.reason().as_ref() == Some(&reason) {'''),
  ('''        rest = rest.trim_start_matches(' ');''', '''        if !super::mutant("29") { rest = rest.trim_start_matches(' '); }'''),
  ('''                pages.insert(0, page.text.clone());''', '''                if super::mutant("30") { pages.push(page.text.clone()) } else { pages.insert(0, page.text.clone()) }'''),
  ('''        let _ = creating.wait_for(|count| *count == 0).await;''', '''        if !super::mutant("31") { let _ = creating.wait_for(|count| *count == 0).await; }'''),
  ('''                if matches!(result.session_status, SessionStatus::Exited { .. }) || result.wait_reason == WaitReason::Timeout {''', '''                if !super::mutant("32") && (matches!(result.session_status, SessionStatus::Exited { .. }) || result.wait_reason == WaitReason::Timeout) {'''),
  ('''            if self.dialect == Dialect::Bash {''', '''            if self.dialect == Dialect::Bash && !super::mutant("33") {'''),
 ],
 'jobs.rs': [
  ('''        let receiver = ctx.receiver()?.to_owned();''', '''        let receiver = ctx.receiver().filter(|_| !super::mutant("6"))?.to_owned();'''),
  ('''                    .filter(|preset| preset.as_str() != receiver)''', '''                    .filter(|preset| preset.as_str() != receiver && !super::mutant("23"))'''),
  ('''            scope_ctx
                .effect_async(move || {''', '''            (if super::mutant("7") { self.ctx.clone() } else { scope_ctx.clone() })
                .effect_async(move || {'''),
  ('''        if !matches!(
            scope_ctx.fiber().state(),''', '''        if !super::mutant("10") && !matches!(
            scope_ctx.fiber().state(),'''),
 ],
}
for f, subs in edits.items():
    s = open(D+f).read()
    if not os.path.exists(B+f): shutil.copy(D+f, B+f)
    for old, new in subs:
        assert s.count(old) == 1, (f, old[:60], s.count(old))
        s = s.replace(old, new)
    open(D+f, 'w').write(s)
print('applied')
