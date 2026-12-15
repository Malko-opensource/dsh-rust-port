import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {backendDiagnosticContract,backendDiagnosticSources,backendDiagnosticTarget} from './backend-diagnostic.mjs';
const read=p=>readFileSync(new URL('../'+p,import.meta.url),'utf8');
test('backend error and pre-disposal composition rules match pinned diagnostics',()=>{
  const map=new Map(backendDiagnosticSources.map(p=>[p,read('upstream/adapters/'+p)]));
  assert.equal(backendDiagnosticContract(map),read(backendDiagnosticTarget));
  const [desktop,fatal,snapshot]=backendDiagnosticSources;
  const change=(p,old,replacement)=>{const altered=new Map(map);assert.ok(map.get(p).includes(old));altered.set(p,map.get(p).replace(old,replacement));return backendDiagnosticContract(altered);};
  assert.match(change(fatal,'64 * 1024','32 * 1024'),/FATAL_CHARS: usize = 32768/);
  assert.match(change(snapshot,'rows.slice(0, 256)','rows.slice(0, 200)'),/PLUGIN_CAP: usize = 200/);
  assert.throws(()=>change(desktop,".join('\\n')",".join(',')"),/projection/);
  assert.throws(()=>change(fatal,'visit(value.cause)','visit(error.cause)'),/traversal/);
  assert.throws(()=>change(snapshot,'Object.getOwnPropertySymbols(store)','Object.keys(store)'),/observations/);
});
