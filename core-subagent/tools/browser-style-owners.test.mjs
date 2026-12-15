import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {root} from './convert.mjs';
import {referenceBytes} from './reference-values.mjs';
import {clientBuildPreset} from './discover-package-clients.mjs';
import {browserStyleOwners,packagedStyleMetadata} from './browser-style-owners.mjs';

test('stylesheet symbols use their compiled selector and publish once per statically imported package chunk',()=>{
  const manifest=JSON.parse(readFileSync(join(root,'upstream/translated.json')));
  const preset=referenceBytes(manifest.packageClientInputs.find(r=>r.path===clientBuildPreset));
  const styles=new Map(),sources=new Map(),packages=new Map();
  const arr=['main','dependency'];
  for(const key of arr){
    const dir='packages/ui/'+key, file=dir+'/src/panel.module.css';
    styles.set(file,Buffer.from('.active {color:red}'));
    packages.set(dir+'/package.json',{raw:JSON.stringify({name:'@app/'+key})});
    sources.set(dir+'/src/page.ts',"import css from './panel.module.css';export const on=css.active");
  }
  const owners=browserStyleOwners({sources,styles,packages,preset});
  const [one,two]=[...owners.values()];
  const getClass=r=>JSON.parse(r.js.slice('export default '.length,-2)).active;
  assert.notEqual(getClass(one),getClass(two));
  assert.ok(one.css.includes('.'+getClass(one)));
  assert.match(one.declaration,/"active": string/);
  const registry=new Map([...owners.values()].map(r=>[r.target,r]));
  const graph=new Map([['app/src/page.js',"import './helper.js'; export * from './helper.js'; import('./late.js');"],
    ['app/src/helper.js',"import './client-modules/packages/ui/main/src/panel.module.css.js';"],
    ['app/src/late.js',"import './client-modules/packages/ui/dependency/src/panel.module.css.js';"]]);
  assert.deepEqual(packagedStyleMetadata('app/src/page.js','@app/main',graph,registry).map(s=>s.key),['src/panel.module.css']);
  assert.deepEqual(packagedStyleMetadata('app/src/late.js','@app/main',graph,registry).map(s=>s.key),['node_modules/@app/dependency/src/panel.module.css']);
  styles.set(one.path,Buffer.from('.active { background:url(./absent.png) }'));
  assert.equal(browserStyleOwners({sources,styles,packages,preset}).has(one.path),false);
});
