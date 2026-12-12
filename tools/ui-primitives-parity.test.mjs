// Behavior parity of the Svelte ui-primitives against the pinned original React components and hooks.
// Runs tools/ui-test/primitives-parity.test.js (components), primitives-hooks-parity.test.js (hooks) and
// primitives-stateful-parity.test.js (primitives inside stateful owners)
// under tools/ui-test/primitives-parity.config.mjs (the shared ui-test config plus source resolution of the original
// install's workspace utilities). Passes only when vitest exits 0, both files ran without a collection error, and
// every case in each passed (none skipped).
// Run: node --test tools/ui-primitives-parity.test.mjs
// Needs the runnable original install at ../dsh-rust-port-checks/original-841f76d next to this repository (React 19.3.1).
import {ORIGINAL_ROOT} from './sibling-repos.mjs';
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {existsSync,mkdtempSync,readFileSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {test} from 'node:test';
import {fileURLToPath} from 'node:url';

const root=fileURLToPath(new URL('../',import.meta.url));
const original=ORIGINAL_ROOT+'/packages/client/ui-primitives/src/client/index.ts';
const suites=['tools/ui-test/primitives-parity.test.js','tools/ui-test/primitives-hooks-parity.test.js','tools/ui-test/primitives-stateful-parity.test.js'];

test('ui-primitives render and behave like the original React components',{timeout:900000},()=>{
  // A missing original install fails the gate: without it nothing is compared.
  assert.ok(existsSync(original),'original install missing: '+original);
  const dir=mkdtempSync(join(tmpdir(),'primitives-parity-'));
  const report=join(dir,'report.json');
  try {
    const run=spawnSync(process.execPath,[join(root,'node_modules/vitest/vitest.mjs'),'run',
      '--config','tools/ui-test/primitives-parity.config.mjs',...suites,
      '--reporter=json','--outputFile='+report],{cwd:root,encoding:'utf8',maxBuffer:1<<26});
    const output=run.stderr+run.stdout;
    assert.ok(existsSync(report),'vitest wrote no report:\n'+output);
    const files=JSON.parse(readFileSync(report,'utf8')).testResults;
    let passed=0,total=0;
    for(const suite of suites) {
      const file=files.find(entry=>resolve(entry.name)===resolve(root,suite));
      assert.ok(file,`${suite} did not run`);
      const results=file.assertionResults;
      const failed=results.filter(result=>result.status!=='passed');
      for(const result of failed) console.log(`${suite} ${result.status}: ${result.title}\n${(result.failureMessages??[]).join('\n').slice(0,4000)}`);
      assert.equal(file.status,'passed',`${suite} failed: ${file.message ?? ''}`);
      assert.ok(results.length>0,`${suite} ran no cases`);
      assert.deepEqual(failed.map(result=>result.title),[],`${suite} has cases that did not pass`);
      passed+=results.length-failed.length; total+=results.length;
    }
    console.log(`parity cases: ${passed}/${total} passed`);
    assert.equal(run.status,0,'vitest exited with status '+run.status+'\n'+output.slice(-4000));
  } finally {
    rmSync(dir,{recursive:true,force:true});
  }
});
