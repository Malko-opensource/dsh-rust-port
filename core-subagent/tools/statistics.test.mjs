import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {existsSync,readFileSync} from 'node:fs';
import test from 'node:test';
import {compile} from 'svelte/compiler';
import {statisticsFiles,statisticsSources,statisticsTargets} from './statistics.mjs';

const blobs = {
  index:'f8a1fdd7012dc4f05d810e694d8fb27594ca5fed',
  'stats-definition':'8e60aa6ec9c16d8aea5f9c70ef89d4323590e102',
  'stats-fold':'b4fec5c1a85f926460aba414a9f5701a58178ceb',
  'stats-aggregate':'60feadcb83c3107331faeab464d16d27b5e3e683',
  'stats-snapshot-builder':'a481baceeb7aa9b62834085b25b3ab447348f94c',
  StatsTable:'7798ca91bfba4a990fac3598e84f8a6b9726e428',
  StatsView:'f2cbc9d0d5d5a666598d5e864c2d7c8aba4f76a1',
  SegmentedControl:'ffbe2a819e5d334bc52dd9627ffadd33fde98d07',
};
const local = p => new URL('../'+p,import.meta.url);
function pinned() {
  return new Map(statisticsSources.map(path=>{
    const staged=['adapters','client','tsx-projections','style-types','presentation'].map(dir=>local('upstream/'+dir+'/'+path)).find(existsSync);
    assert.ok(staged,path);
    const data=readFileSync(staged);
    const id = createHash('sha1').update('blob '+data.length+'\0').update(data).digest('hex');
    assert.equal(id,blobs[path.split('/').pop().replace(/\.tsx?$/u,'')],path);
    return [path,data];
  }));
}
test('Statistics renderer and its event definitions replay from the pinned browser modules',()=>{
  const inputs=pinned(),files=statisticsFiles(inputs);
  assert.deepEqual([...files.keys()].sort(),statisticsSources.flatMap(statisticsTargets).sort());
  for(const [p,bytes] of files) {
    assert.equal(bytes,readFileSync(local(p),'utf8'),p);
    if(p.endsWith('.svelte')) for(const generate of ['client','server']) compile(bytes,{filename:p,generate});
  }
  const path = statisticsSources.find(path=>path.endsWith('/stats-fold.ts'));
  inputs.set(path,'import "./unknown-value.ts";\n'+inputs.get(path));
  assert.throws(()=>statisticsFiles(inputs),/Unreviewed browser dependency/);
});
