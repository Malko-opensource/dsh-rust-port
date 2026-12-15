import test from 'node:test';
import assert from 'node:assert/strict';
import {desktopLanguagePreference} from '../app/src/desktop-language.js';

test('only explicit language writes persist, including a choice already active',async()=>{
  const saves=[];
  const host=desktopLanguagePreference('ja', id=>saves.push(id));
  let applied=0;
  const release=host.subscribe(()=>applied++);
  assert.deepEqual(host.getSnapshot(),{value:{preference:'ja'}});
  assert.deepEqual(saves,[]);
  assert.equal(await host.set('other','de'),false);
  assert.equal(await host.set('preference','ja'),true);
  assert.deepEqual(saves,['ja']);
  assert.equal(applied,1);
  release();
  assert.equal(await host.set('preference','fr'),true);
  assert.equal(applied,1);
});
test('serialized writes never adopt a superseded language',async()=>{
  const saves=[],adopted=[];
  let finishFirst;
  const host=desktopLanguagePreference(null, id=>{
    saves.push(id);
    if (id==='ja') return new Promise(resolve=>{ finishFirst=resolve; });
  });
  host.subscribe(()=>adopted.push(host.getSnapshot().value.preference));
  const first=host.set('preference','ja'),second=host.set('preference','de');
  await Promise.resolve();
  assert.deepEqual(saves,['ja']);
  finishFirst();
  assert.equal(await first,true);
  assert.equal(await second,true);
  assert.deepEqual(saves,['ja','de']);
  assert.deepEqual(adopted,['de']);
});
