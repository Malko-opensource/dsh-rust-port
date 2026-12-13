import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {existsSync, readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {test} from 'node:test';
import {fileURLToPath} from 'node:url';
import {compile} from 'svelte/compiler';
import {trajectoryResultOwnerFiles,trajectoryResultViewFiles,resultViewSource,resultOwnerSource} from './trajectory-result-source.mjs';

const root = fileURLToPath(new URL('../../../',import.meta.url));
const read = path => readFileSync(resolve(root,path),'utf8');
function source(file) {
  const locations = ['upstream/adapters','upstream/client',process.env.DSH_PINNED_SOURCE_ROOT].filter(Boolean);
  return read(locations.map(folder => resolve(root,folder,file)).find(existsSync));
}
test('replays pinned result selection, stale-owner check, cancellation, session binding and diagnostics', () => {
  const table = source(resultViewSource), index = source(resultOwnerSource);
  for (const [path,raw,blob,lower] of [[resultViewSource,table,'b3a97ab814d6ca1f60f344a36bbbd07dbb407eaf',trajectoryResultViewFiles],
    [resultOwnerSource,index,'28bf045ab43ccf360ea00c1df880abb32d7738c3',trajectoryResultOwnerFiles]]) {
    assert.equal(createHash('sha1').update('blob ' + Buffer.byteLength(raw) + '\0').update(raw).digest('hex'),blob,path);
    for (const [target,code] of lower(raw)) assert.equal(read(target),code,target);
  }
  assert.throws(() => trajectoryResultViewFiles(table.replace('[resultSeq, watchToolResult]', '[resultSeq]')),/effect/);
  assert.throws(() => trajectoryResultOwnerFiles(index.replace('createToolResultWatcher(ctx.remote,', 'createToolResultWatcher(other.remote,')),/factory/);
  for (const component of ['SessionTranscript','transcript-feedback/TrajectoryLedger','transcript-feedback/TrajectoryResult']) {
    const filename = 'app/src/' + component + '.svelte';
    for (const generate of ['client','server']) assert.deepEqual(compile(read(filename),{filename,generate}).warnings,[]);
  }
  assert.match(read('app/src/SessionTranscript.svelte'),/ctx.inject\(\['remote','remote\.toolResults'\]/);
});
