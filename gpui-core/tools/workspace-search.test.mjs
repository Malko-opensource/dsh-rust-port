import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { workspaceSearchContract, workspaceSearchSources, workspaceSearchTarget } from './workspace-search.mjs';

const read = name => readFileSync(new URL('../' + name, import.meta.url), 'utf8');

test('packaged workspace search accepts original budgets, argv, diagnostics and subprocess environment', () => {
  const sources = new Map(workspaceSearchSources.map(p => [p, read('upstream/adapters/' + p)]));
  const lock = read('upstream/browser-dependencies/pnpm-lock.yaml');
  const generated = workspaceSearchContract(sources,lock);
  assert.equal(generated,read(workspaceSearchTarget));
  const [api,search,rg,,env] = workspaceSearchSources;
  const change = (path,before,after) => {
    const copy = new Map(sources);
    assert.ok(copy.get(path).includes(before));
    copy.set(path,copy.get(path).replace(before,after));
    return workspaceSearchContract(copy,lock);
  };
  assert.match(change(api,'maxResults: z.number().step(1).min(1).default(512)','maxResults: z.number().step(1).min(1).default(17)'), /MAX_RESULTS: f64 = 17.0/);
  assert.match(change(search,"'.bzr', '.jj'","'.versioned', '.jj'"), /"\.versioned"/);
  assert.throws(()=>change(search,"readRipgrepLines(handle, '\\0'","readRipgrepLines(handle, '\\n'"),/record framing/);
  assert.throws(()=>change(search,'listed === spec.maxEntries','listed > spec.maxEntries'),/admission/);
  assert.throws(()=>change(rg,'await handle.waitForExit()','void handle.waitForExit()'),/process contract/);
  assert.throws(()=>change(env,'!SENSITIVE_ENV_PATTERN.test(key)','true'),/child environment/);
});
