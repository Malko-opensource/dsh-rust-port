import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {startupBoundary, startupBoundarySource, startupBoundaryTarget} from './startup-boundary.mjs';
import {bootBoundaryCases} from './reference-startup-boundary.mjs';

const read=path=>readFileSync(new URL('../'+path,import.meta.url),'utf8');

test('the boot failure wrapper follows the pinned phase and error traversal',()=>{
  const raw=read('upstream/adapters/'+startupBoundarySource);
  assert.equal(startupBoundary(raw),read(startupBoundaryTarget));
  const renamed=raw.replace("stage = 'plugin tree failed to load'","stage = 'plugin tree activation failed'");
  assert.notEqual(renamed,raw);
  assert.match(startupBoundary(renamed),/plugin tree activation failed/);
  const mutated=raw.replace('while (deepest instanceof Error && !seen.has(deepest)','while (deepest instanceof Error && seen.has(deepest)');
  assert.notEqual(mutated, raw);
  assert.throws(()=>startupBoundary(mutated),/cause-chain/);
});

test('the original boot distinguishes stages, nested aggregates and retained UTF-16',async()=>{
  const manifest=JSON.parse(read('upstream/translated.json'));
  const {expected}=await bootBoundaryCases(manifest.adapted);
  assert.deepEqual(expected, [
    'dsh: host preparation failed: early settings',
    'dsh: plugin tree failed to load: mount\nactivity stack',
    'dsh: plugin tree failed to load: outer\ngroup\nprovider one\ncause\nchild\nprovider one\ncause',
    'dsh: plugin tree failed to load: left',
    'dsh: host preparation failed: \ud800 warning',
  ]);
});
