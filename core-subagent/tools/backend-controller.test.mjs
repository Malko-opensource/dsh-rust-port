import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {backendControllerContract,backendControllerSources,backendControllerTarget} from './backend-controller.mjs';

const read=path=>readFileSync(new URL('../'+path,import.meta.url),'utf8');
test('backend controller gates, original failures and ownership checks regenerate together',()=>{
  const inputs=new Map(backendControllerSources.map(p=>[p,read('upstream/adapters/'+p)]));
  assert.equal(backendControllerContract(inputs),read(backendControllerTarget));
  function change(from,to) {
    const next=new Map(inputs),path=backendControllerSources[0];
    assert.ok(next.get(path).includes(from));
    next.set(path,next.get(path).replace(from,to));
    return next;
  }
  assert.match(backendControllerContract(change('desktop backend startup and cleanup failed','aggregate error')),/STARTUP_AND_CLEANUP: &str = "aggregate error"/);
  assert.throws(()=>backendControllerContract(change('await previous?.cleanup','void previous?.cleanup')),/await previous/);
  assert.throws(()=>backendControllerContract(change('cleanupError !== error','cleanupError === error')),/cleanupError/);
  assert.throws(()=>backendControllerContract(change("if (this.current.phase !== 'ready') return","if (this.current.phase === 'ready') return")),/ready/);
  assert.throws(()=>backendControllerContract(change('Promise.allSettled([','Promise.all([')),/allSettled/);
});
