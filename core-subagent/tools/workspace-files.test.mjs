import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { workspaceFilesContract, workspaceFilesSources, workspaceFilesTarget } from './workspace-files.mjs';

const read = path => readFileSync(new URL('../' + path, import.meta.url), 'utf8');

test('workspace byte limits, errors and native versions regenerate from the pinned host source', () => {
  const sources = new Map(workspaceFilesSources.map(path => [path, read('upstream/adapters/' + path)]));
  assert.equal(workspaceFilesContract(sources), read(workspaceFilesTarget));
  const [owner, local] = workspaceFilesSources;
  const changed = (path, before, after) => {
    const copy = new Map(sources);
    const source = sources.get(path);
    assert.ok(source.includes(before));
    copy.set(path, source.replace(before, after));
    return copy;
  };
  assert.match(workspaceFilesContract(changed(owner, 'offset plus length must stay a safe integer',
    'derived range diagnostic')), /const UNSAFE_END: &str = "derived range diagnostic"/);
  assert.throws(() => workspaceFilesContract(changed(local, 'info.ctimeNs}', 'info.birthtimeNs}')), /native version field/);
  assert.throws(() => workspaceFilesContract(changed(owner, '${this.config.maxBytes} byte cap', '${this.otherLimit} byte cap')),
    /range_cap/);
  assert.throws(() => workspaceFilesContract(changed(owner, "'workspace-file/not-found', `no entry at \"${path}\"",
    "'workspace-file/missing', `no entry at \"${path}\"")), /workspace-file\/not-found/);
});

test('text limits and sample size are lowered and unsupported paging or decoding fails', () => {
  const sources = new Map(workspaceFilesSources.map(path => [path, read('upstream/adapters/' + path)]));
  const [api, fs] = workspaceFilesSources;
  function change(path, before, after) {
    const changed = new Map(sources);
    assert.ok(sources.get(path).includes(before));
    changed.set(path, sources.get(path).replace(before, after));
    return workspaceFilesContract(changed);
  }
  assert.match(change(api, 'min(1).default(5000)', 'min(1).default(2500)'), /DEFAULT_MAX_LINES: f64 = 2500.0/);
  assert.match(change(fs, 'BINARY_SAMPLE_BYTES = 8192', 'BINARY_SAMPLE_BYTES = 4096'), /BINARY_SAMPLE_BYTES: usize = 4096/);
  assert.match(change(api, "chunk.indexOf('\\n', position)", "chunk.indexOf('|', position)"), /PAGE_SEPARATOR: &str = "\|"/);
  assert.throws(() => change(api, "lines.join('\\n')", "lines.join('\\r')"), /page delimiters/);
  assert.throws(() => change(api, 'if (current.length > 0) complete()', 'complete()'), /text page/);
  assert.throws(() => change(fs, 'const decoder = new TextDecoder(\'utf-8\', { fatal: true })',
    'const decoder = new TextDecoder(\'utf-8\', { fatal: false })'), /text page/);
});
