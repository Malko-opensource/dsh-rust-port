import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {existsSync,readFileSync} from 'node:fs';
import test from 'node:test';
import {compile,compileModule} from 'svelte/compiler';
import {rowMarqueeFiles,rowMarqueeSources,rowMarqueeTargets} from './row-marquee.mjs';

const local=path=>new URL('../'+path,import.meta.url);
const originals=['0bbf0d3b3d498a85c1a77a8977dd38c8d75caa75','00d8862dd5e7097b5bdb54fe1121e0bca07bb526'];
function inputs() {
  return new Map(rowMarqueeSources.map((path,i)=>{
    const source=['adapters','tsx-projections','style-types','presentation'].map(dir=>local('upstream/'+dir+'/'+path)).find(existsSync);
    assert.ok(source,path);
    const data=readFileSync(source);
    assert.equal(createHash('sha1').update('blob '+data.length+'\0').update(data).digest('hex'),originals[i]);
    return [path,data.toString()];
  }));
}
test('the session-title marquee hook and span replay from their pinned owners',()=>{
  const source=inputs(), files=rowMarqueeFiles(source);
  assert.deepEqual([...files.keys()],rowMarqueeSources.flatMap(rowMarqueeTargets));
  for (const [path,code] of files) {
    assert.equal(readFileSync(local(path),'utf8'),code);
    for (const generate of ['client','server']){
      if(path.endsWith('.svelte'))compile(code,{filename:path,generate});
      if(path.endsWith('.svelte.js'))compileModule(code,{filename:path,generate});
    }
  }
  assert.throws(()=>rowMarqueeFiles(new Map(source).set(rowMarqueeSources[0],source.get(rowMarqueeSources[0])+'\nstartBackgroundTask();')),/module initialization/);
  assert.throws(()=>rowMarqueeFiles(new Map(source).set(rowMarqueeSources[1],source.get(rowMarqueeSources[1]).replace('onPointerEnter={marquee.onPointerEnter}','onPointerEnter={marquee.onPointerLeave}'))),/row pointer handlers/);
});
