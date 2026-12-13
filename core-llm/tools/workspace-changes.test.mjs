import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { workspaceChangesContract, workspaceChangesSources, workspaceChangesTarget } from './workspace-changes.mjs';

const read = p => readFileSync(new URL('../' + p, import.meta.url), 'utf8');

test('workspace changes regenerate the source watch frames and original POSIX/Windows descent cases', () => {
  const sources = new Map(workspaceChangesSources.map(p => [p, read('upstream/adapters/' + p)]));
  const generated = workspaceChangesContract(sources);
  assert.equal(generated, read(workspaceChangesTarget));
  const [changes, descent, cases] = workspaceChangesSources;
  const rewrite = (path,before,after) => {
    const modified = new Map(sources);
    assert.ok(modified.get(path).includes(before));
    modified.set(path, modified.get(path).replace(before,after));
    return modified;
  };
  assert.match(workspaceChangesContract(rewrite(cases, "toBe('src/lib')", "toBe('moved')")), /Some\("moved"\)/);
  assert.throws(() => workspaceChangesContract(rewrite(changes,'observed.targetKey !== target.targetKey','observed.displayPath !== target.displayPath')), /identity filter/);
  assert.throws(() => workspaceChangesContract(rewrite(changes,"yield { kind: 'ready' }","yield { kind: 'pending' }")), /frame metadata/);
  assert.throws(() => workspaceChangesContract(rewrite(changes,'workspaceDescent(root.displayPath, target.displayPath)','workspaceDescent(root.displayPath, path)')), /directory authority/);
  assert.throws(() => workspaceChangesContract(rewrite(descent,"names.includes('..')","names.includes('.')")), /parent traversal/);
});
