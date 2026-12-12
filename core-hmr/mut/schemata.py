# Mutant schemata: apply (python3 -I schemata.py apply) / restore (python3 -I schemata.py restore).
import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import sys, shutil, filecmp, os
R = f'{FACTORY}/dsh-rust-port-checks/core-hmr/runtime/src/plugins/'
H = 'crate::plugins::hmr::mutant'
SITES = {
 'hmr/mod.rs': [
  ('let result = if inner.closing.load(Ordering::SeqCst) {', 'let result = if inner.closing.load(Ordering::SeqCst) && !mutant(1) {'),
  ('if manifest_only && state.lock().unwrap().last_bundles == bundles {', 'if !mutant(2) && manifest_only && state.lock().unwrap().last_bundles == bundles {'),
  ('state.last_inputs = Some(inputs);', 'if !mutant(3) { state.last_inputs = Some(inputs); }'),
  ('if comparison.is_none() || unavailable {', 'if comparison.is_none() || (unavailable && !mutant(6)) {'),
  ('if registered.contains(&filename) || registered.contains(&configured) {', 'if (registered.contains(&filename) || registered.contains(&configured)) && !mutant(7) {'),
  ('if !self.inner.in_transaction() {\n            return Err("HMR profile reconciliation must run inside runExclusive".into());',
   'if !self.inner.in_transaction() && !mutant(12) {\n            return Err("HMR profile reconciliation must run inside runExclusive".into());'),
  ('executing() || self.running_under_current().is_some()\n', 'executing() || (self.running_under_current().is_some() && !mutant(15))\n'),
  ('is_some_and(|transaction| transaction.own)', 'is_some_and(|transaction| transaction.own && !mutant(16))'),
  ('let ino = std::os::unix::fs::MetadataExt::ino(&metadata);', 'let ino = if mutant(18) { 0 } else { std::os::unix::fs::MetadataExt::ino(&metadata) };'),
  ('let after = recomposer.loaded_modules().unwrap_or_default();', 'let after = if mutant(19) { loaded.clone() } else { recomposer.loaded_modules().unwrap_or_default() };'),
  ('pub mod glob;\n', 'pub mod glob;\npub(crate) fn mutant(n: u32) -> bool { std::env::var("HMR_MUT").ok().and_then(|v| v.parse::<u32>().ok()) == Some(n) }\n'),
 ],
 'hmr/watch_config.rs': [
  ('if state.running {\n                return;\n            }', 'if state.running && !super::mutant(4) {\n                return;\n            }'),
  ('pending.last_change = now;\n                    false', 'if !super::mutant(5) { pending.last_change = now; }\n                    false'),
  ('shared.poll();\n        shared.state.lock().unwrap().ready = true;', 'if super::mutant(11) { shared.state.lock().unwrap().ready = true; }\n        shared.poll();\n        shared.state.lock().unwrap().ready = true;'),
  ('(Some(_), Some(pending)) => pending.event != FileEvent::Add,', '(Some(_), Some(pending)) => if super::mutant(17) { state.pending = Some(pending); false } else { pending.event != FileEvent::Add },'),
  ('if !in_transaction {\n            let mut idle', 'if !in_transaction && !super::mutant(13) {\n            let mut idle'),
 ],
 'hmr/live.rs': [
  ('let outcome = self.loader.recompose(&rows, &required_ids);', 'let outcome = if ' + H + '(20) { Default::default() } else { self.loader.recompose(&rows, &required_ids) };'),
 ],
 'hmr/module_files.rs': [
  ('Some(record) => record.as_deref() != Some(identity.key.as_str()),', 'Some(record) => record.as_deref() != Some(identity.key.as_str()) && !' + H + '(10),'),
 ],
 'client_hmr/mod.rs': [
  ('                    watch.dirty = true;\n                }\n                return;\n', '                    watch.dirty = true;\n                }\n                if !' + H + '(8) { return; }\n'),
  ('let graph = self.modules.graph_for(follower.principal.as_ref());', 'let graph = self.modules.graph_for(if ' + H + '(9) { None } else { follower.principal.as_ref() });'),
  ('metadata.ctime() as f64 * 1000.0 + metadata.ctime_nsec() as f64 / 1e6,', 'if ' + H + '(14) { 0.0 } else { metadata.ctime() as f64 * 1000.0 + metadata.ctime_nsec() as f64 / 1e6 },'),
 ],
}
def main():
    for rel, edits in SITES.items():
        path = R + rel; orig = path + '.schemaorig'
        if sys.argv[1] == 'apply':
            shutil.copyfile(path, orig)
            text = open(path).read()
            for old, new in edits:
                assert text.count(old) == 1, (rel, old, text.count(old))
                text = text.replace(old, new)
            open(path, 'w').write(text)
        else:
            shutil.copyfile(orig, path)
            assert filecmp.cmp(orig, path, shallow=False)
            os.remove(orig)
            print('restored', rel)
main()
