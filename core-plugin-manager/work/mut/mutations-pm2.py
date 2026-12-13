# pm2 mutation batches. Usage: mutations-pm2.py <batch> apply|restore|check [log]
import sys, os, shutil, filecmp
HERE = os.path.dirname(os.path.realpath(__file__))
B = os.path.realpath(os.path.join(HERE, '../../runtime/src/plugins')) + '/'
BAK = HERE + '/bak/'
PRISTINE = HERE + '/pristine-newmac/'
BD = 'plugin_manager/bundle_detail.rs'
YN = 'plugin_manager/yaml_nodes.rs'
CK = 'recommendations/creation_kind.rs'
BATCHES = {
 # fix 1 (bundle_detail) + fix 2 map tag
 'a': [
  (BD, "                body.extend_from_slice(&chunk);\n                if body.len() as u64 > max {\n                    return Err(too_large(&url, max));\n                }\n",
       "                body.extend_from_slice(&chunk);\n", 'stops_a_body_without_a_length_at_its_bound'),
  (BD, "                if info.len() > max {\n                    return Err(too_large(path, max));\n                }\n                let Ok(bytes) = std::fs::read(&file) else { return Ok(None) };\n                // The file can grow between its size check and its read.\n                if bytes.len() as u64 > max {\n                    return Err(too_large(path, max));\n                }\n",
       "                let Ok(bytes) = std::fs::read(&file) else { return Ok(None) };\n", 'refuses_a_local_file_over_the_bound'),
  (YN, "Frame::Map(FlatMap { anchored: anchor > 0, tagged: custom(&tag),", "Frame::Map(FlatMap { anchored: anchor > 0, tagged: false,", 'refuses_custom_tags_on_collections_and_accepts_core_ones'),
 ],
 # fixes 3-7 (creation_kind), one mutant per test
 'b': [
  (CK, "        self.record(&agent, &card)?;\n        let (abort, abort_rx) = watch::channel(None);", "        let _ = self.record(&agent, &card);\n        let (abort, abort_rx) = watch::channel(None);", 'a_failed_decision_append_rejects_the_action_and_starts_nothing'),
  (CK, "                Err(error) => return Err(error),\n            };", "                Err(_) => None,\n            };", 'an_undo_whose_listing_fails_rejects_and_keeps_the_decision'),
  (CK, "mkdir(source_directory, Some(0o700))", "mkdir(source_directory, Some(0o755))", 'creates_the_creator_workspace_private'),
  (CK, "        let _ = self.operations.write().await;\n", "", 'unloading_waits_for_an_in_flight_undo'),
  (CK, "                return true;\n            }\n            current = parent", "                return false;\n            }\n            current = parent", 'the_creator_guard_allows_only_listing_under_a_running_creator'),
 ],
 # second mutant per test
 'c': [
  (YN, "Frame::Seq(anchor > 0, custom(&tag), Vec::new())", "Frame::Seq(anchor > 0, false, Vec::new())", 'refuses_custom_tags_on_collections_and_accepts_core_ones'),
  (CK, "    fn act(&self, agent: AgentRef, proposal: Value, verb: String, payload: Option<Value>) -> BoxFuture<'static, Result<Value, String>> {\n        let service = self.0.clone();\n        Box::pin(async move {\n            let _tracked = service.operations.read().await;\n",
       "    fn act(&self, agent: AgentRef, proposal: Value, verb: String, payload: Option<Value>) -> BoxFuture<'static, Result<Value, String>> {\n        let service = self.0.clone();\n        Box::pin(async move {\n", 'unloading_waits_for_an_in_flight_undo'),
  (CK, "Some(\"list_plugins\" | \"list_bundles\" | \"list_version_exemptions\")", "Some(\"list_plugins\" | \"list_version_exemptions\")", 'the_creator_guard_allows_only_listing_under_a_running_creator'),
  (CK, "                // A rejected removal rejects the action and leaves the decision as it was.\n                Some(Err(error)) => return Err(error.message()),", "                Some(Err(_)) => previous.clone(),", 'an_undo_whose_listing_fails_rejects_and_keeps_the_decision'),
 ],
 # the three survivors of c/d, against the strengthened tests
 'e': [
  (CK, "    fn act(&self, agent: AgentRef, proposal: Value, verb: String, payload: Option<Value>) -> BoxFuture<'static, Result<Value, String>> {\n        let service = self.0.clone();\n        Box::pin(async move {\n            let _tracked = service.operations.read().await;\n",
       "    fn act(&self, agent: AgentRef, proposal: Value, verb: String, payload: Option<Value>) -> BoxFuture<'static, Result<Value, String>> {\n        let service = self.0.clone();\n        Box::pin(async move {\n", 'unloading_waits_for_an_in_flight_undo'),
  (CK, "                // A rejected removal rejects the action and leaves the decision as it was.\n                Some(Err(error)) => return Err(error.message()),", "                Some(Err(_)) => previous.clone(),", 'an_undo_whose_removal_fails_rejects_and_keeps_the_decision'),
  (CK, "                Some(reason) => PreToolDecision::Deny { reason, info: None },", "                Some(_) => decision,", 'the_creator_guard_allows_only_listing_under_a_running_creator'),
 ],
 'd': [
  (YN, "        !(tag.handle == \"tag:yaml.org,2002:\" && matches!", "        !(tag.handle == \"never\" && matches!", 'refuses_custom_tags_on_collections_and_accepts_core_ones'),
  (CK, "                Some(reason) => PreToolDecision::Deny { reason, info: None },", "                Some(_) => decision,", 'the_creator_guard_allows_only_listing_under_a_running_creator'),
 ],
}
batch, cmd = sys.argv[1], sys.argv[2]
M = BATCHES[batch]
files = sorted({f for f, *_ in M})
if cmd == 'dry':
    for f, old, _, t in M: print(open(B + f).read().count(old), t)
elif cmd == 'apply':
    os.makedirs(BAK, exist_ok=True)
    for f in files:
        b = BAK + f.replace('/', '__')
        assert not os.path.exists(b), ('backup left', b)
        shutil.copy2(B + f, b)
    for f, old, new, _ in M:
        s = open(B + f).read(); assert s.count(old) == 1, (f, old[:60], s.count(old))
        open(B + f, 'w').write(s.replace(old, new))
    print('applied', len(M))
elif cmd == 'restore':
    for f in files:
        b = BAK + f.replace('/', '__')
        if os.path.exists(b): shutil.copy(b, B + f); os.remove(b)
    for f in files:
        print(f, 'identical' if filecmp.cmp(B + f, PRISTINE + f, shallow=False) else 'DIFFERS')
elif cmd == 'check':
    log = open(sys.argv[3], errors='replace').read().splitlines()
    for f, _, _, t in M:
        caught = any(('FAILED' in l or 'panicked' in l) and t in l for l in log)
        print('CAUGHT  ' if caught else 'SURVIVED', f, t)
