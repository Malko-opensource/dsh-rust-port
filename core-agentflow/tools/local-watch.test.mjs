import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { localWatchContract, localWatchSources, localWatchTarget } from './local-watch.mjs';

const read = p => readFileSync(new URL('../' + p, import.meta.url), 'utf8');
const upstreamLock = read('upstream/browser-dependencies/pnpm-lock.yaml');

test('local watch regenerates the pinned root, traversal and dispatch rules', () => {
  const sources = new Map(localWatchSources.map(p => [p, read('upstream/adapters/' + p)]));
  const [local, manifest] = localWatchSources;
  assert.equal(localWatchContract(sources, upstreamLock), read(localWatchTarget));
  function change(path, before, after) {
    const modified = new Map(sources);
    assert.ok(modified.get(path).includes(before));
    modified.set(path, modified.get(path).replace(before, after));
    return localWatchContract(modified, upstreamLock);
  }
  assert.match(change(local, 'directory ? path : dirname(path)', 'directory ? dirname(path) : path'), /if directory \{ path.parent\(\).unwrap_or\(path\) \} else \{ path \}/);
  assert.match(change(local, 'if (directory || resolve(entry) === path)', 'if (directory && resolve(entry) === path)'), /directory && entry == path/);
  assert.throws(() => change(local, 'ignoreInitial: true, depth: 0', 'ignoreInitial: true, depth: 1'), /options/);
  assert.throws(() => change(local, "await once(watcher, 'ready', { signal })", "await once(watcher, 'ready')"), /acquisition or release/);
  assert.throws(() => change(manifest, '"chokidar": "5.0.0"', '"chokidar": "5.0.1"'), /input/);
});

test('Windows watch projects the pinned polling environment and binary extension table', () => {
  const policy = JSON.parse(read('tools/local-watch-chokidar.json'));
  assert.equal(policy.integrity, 'sha512-TQMmc3w+5AxjpL8iIiwebF73dRDF4fBIieAqGn9RGCWaEVwQ6Fb2cGe31Yns0RRIzii5goJ1Y7xbMwo1TxMplw==');
  const sources = new Map(localWatchSources.map(p => [p, read('upstream/adapters/' + p)]));
  const tampered = upstreamLock.replace('chokidar@' + policy.version + ':\n    resolution: {integrity: ' + policy.integrity,
    'chokidar@' + policy.version + ':\n    resolution: {integrity: sha512-other');
  assert.notEqual(tampered, upstreamLock);
  assert.throws(() => localWatchContract(sources, tampered), /locked Chokidar integrity/);
  const result = localWatchContract(sources, upstreamLock);
  for (const [name, value] of [['POLL_MODE',policy.usePolling],['POLL_INTERVAL',policy.intervalEnv]]) {
    assert.ok(result.includes(name + ': &str = ' + JSON.stringify(value)));
  }
  assert.ok(result.includes('INTERVAL_MS: u32 = ' + policy.interval));
  assert.ok(result.includes('BINARY_INTERVAL_MS: u32 = ' + policy.binaryInterval));
  assert.ok(policy.binaryExtensions.includes('pdf') && !policy.binaryExtensions.includes('txt'));
  for (const ext of policy.binaryExtensions) assert.ok(result.includes('    ' + JSON.stringify(ext) + ','));
});
