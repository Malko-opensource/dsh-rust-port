import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {compile} from 'svelte/compiler';
import {trajectoryTimingFiles,timingSource} from './timing-source.mjs';
const read=file=>readFileSync(new URL('../../../'+file,import.meta.url),'utf8');

test('the request timing render family closes over the pinned four components and the existing duration and selection owners',()=>{
  const src=read('upstream/adapters/'+timingSource);
  assert.equal(createHash('sha1').update('blob '+Buffer.byteLength(src)+'\0').update(src).digest('hex'),'b3a97ab814d6ca1f60f344a36bbbd07dbb407eaf');
  const [[target,code]]=trajectoryTimingFiles(src);
  assert.equal(code,read(target));
  for(const name of ['RequestTiming','RecordTiming','AssistantTimingPanel','StartedAtValue'])assert.ok(code.includes(name));
  assert.match(code,/const StartedAtValue = mounted/);
  assert.match(code,/\.\.\/\.\.\/client-modules\/packages\/client\/ui-trajectory\/src\/client\/trajectory-record\.js/);
  assert.doesNotMatch(code,/from ["']react["']|useState\(/);
  for(const [from,to] of [
    ['window.getSelection()','window.fetch("unused")'],
    ['setShowUnix(current => !current)','setShowUnix(globalValue())'],
    ['setShowUnix(current => !current)','timestamp = 0'],
    ['title={showUnix ?', 'onMouseOver={showUnix ?'],
    ['selectedRequestRecordTemplates.map(currentRecord)','selectedRequestRecordTemplates.map(otherRecord)'],
  ]){assert.notEqual(src.replace(from,to),src);assert.throws(()=>trajectoryTimingFiles(src.replace(from,to)),/Unproven/);}
  for(const file of ['app/src/trajectory-cell/RequestTimingView.svelte','app/src/transcript-feedback/RequestInspection.svelte'])
    for(const generate of ['client','server'])assert.deepEqual(compile(read(file),{filename:file,generate}).warnings,[]);
  assert.equal((read('app/src/transcript-feedback/RequestInspection.svelte').match(/<RequestTimingView\b/g)??[]).length,2);
});
