import test from 'node:test';
import assert from 'node:assert/strict';
import {mkdir, mkdtemp, rm, writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {dirname, join, posix} from 'node:path';
import {pathToFileURL} from 'node:url';
import ts from 'typescript';
import {root} from './convert.mjs';
import {projectionLinkStage} from './reference-browser-projection-links.mjs';
import {browserDeclarations,browserModule} from './browser-declarations.mjs';
import {browserRuntimeLinks} from './browser-runtime-links.mjs';
import {existingProjectionForwards,nativeOnlyBrowserSources,projectionFacadeCandidates,browserProjectionFacades} from './browser-projection-facades.mjs';
import {retainedBrowserValues} from './retained-browser-values.mjs';

const path='fixture/base.ts', target='app/src/ported/fixture/previous.js';
const canonical='app/src/client-modules/fixture/base.js';

test('a projected function and a complete existing owner share the same binding across a rewritten package import',()=>{
  const peer='fixture/id.ts',old='app/src/ported/fixture/number.js',actual='app/src/connection/id.js';
  const src='export function number(x:number){return x} export function text(x:string){return x}';
  const opts=inputs('import {number} from "ids"; export function size(n:number){return number(n)}',{
    declarations:['size'],exports:['size'],imports:{ids:['number']},specifiers:{ids:'./number.js'}});
  const tree=ts.createSourceFile(peer,src,ts.ScriptTarget.Latest,true);
  const projection={target:old,declarations:['number'],exports:['number']},whole={target:actual,imports:{}};
  opts.adapted.push({path:peer,targets:[old,actual],projection,browserModule:whole});
  opts.sources.set(peer,src);opts.owners.set(peer,actual);
  opts.generated.set(old,browserDeclarations(tree,projection));opts.generated.set(actual,browserModule(tree,whole));
  opts.resolve=s=>s==='ids'?peer:undefined;
  const forwards=existingProjectionForwards(opts);
  assert.deepEqual(forwards.get(old).names,['number']);assert.match(forwards.get(old).js,/export \{ number \} from/);
  assert.equal(projectionFacadeCandidates(opts).size,0);
  assert.equal(projectionFacadeCandidates({...opts,forwards}).get(path).required[0].ownerTarget,actual);
  opts.generated.set(actual,'export function number(){return -1}');
  assert.equal(existingProjectionForwards(opts).size,0);
  const native={track:'runtime',path:'core.ts',targets:['runtime/src/core.rs']};
  assert.deepEqual([...nativeOnlyBrowserSources([native,{...native,path:'mixed.ts',targets:[...native.targets,actual]}])],['core.ts']);
});

test('an existing TypeScript value owner must have identical JS and locked external imports',()=>{
  const path='p/src/index.ts',target='app/src/Search.ts',a=[{path,targets:[target]}];
  const src='import type {Input} from "./types"; import sorter from "sorter"; export function find(x:Input){return sorter(x)}';
  const dest=src.replace('import type {Input} from "./types";','type Input=string;');
  const pin={specifier:'sorter',version:'1.0.0'},libs={pin:s=>s==='sorter'?pin:undefined};
  const run=(actual,library=libs)=>retainedBrowserValues(a,()=>src,()=>actual,library);
  assert.deepEqual(run(dest)[0].external,[pin]);assert.deepEqual(run(dest.replace('sorter(x)','sorter([x])')),[]);
  assert.deepEqual(run(dest,{pin:()=>undefined}),[]);
});
const trace='browser-projection-facade-fixture';
const mixed=`
import './side.ts';
import { peer } from './peer.ts';
export class Cell {
  static mark = Symbol('class identity');
  static { globalThis[Symbol.for('browser-projection-facade-fixture')]?.push('class'); }
}
export function make() { return new Cell() }
export const singleton = { key: Symbol() };
export function fromPeer() { return peer() }
`;
function inputs(source=mixed, data={declarations:['Cell','make','singleton'],exports:['Cell','make','singleton']}) {
  const p={target,...data};
  const tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true);
  const sources=new Map([[path,source],['fixture/peer.ts',"import {Cell} from './base.ts'; export function peer(){ return Cell }"],
    ['fixture/side.ts',"globalThis[Symbol.for('browser-projection-facade-fixture')]?.push('side'); export {};"],
    ['fixture/use.ts',"import * as whole from './base.ts'; export {whole}; export function later(){return import('./base.ts')}"]]);
  const adapted=[{path,projection:p,targets:[target]}], generated=new Map([[target,browserDeclarations(tree,p)]]);
  const owners=new Map(),resolve=(spec,from)=>posix.join(posix.dirname(from),spec);
  return {root,sources,adapted,generated,owners,resolve};
}
async function linkedFixture(){
  const opts=inputs(), candidates=projectionFacadeCandidates(opts);
  assert.ok(candidates.has(path));
  const checked=await browserRuntimeLinks({...opts,roots:['fixture/use.ts']});
  assert.deepEqual([...checked.failures],[]);
  const facades=browserProjectionFacades({candidates,values:checked.values});
  const row=facades.get(path);
  assert.equal(row.ownerTarget,canonical);
  return {opts,candidates,checked,row};
}
test('the old surface forwards exactly its original names only after complete cyclic ESM linkage',async()=>{
  const {candidates,checked,row}=await linkedFixture();
  assert.deepEqual(row.names,['Cell','make','singleton']);
  assert.equal(row.js,'export { Cell, make, singleton } from "../../client-modules/fixture/base.js";\n');
  assert.deepEqual([...browserProjectionFacades({candidates,values:[]})],[]);
  assert.throws(()=>browserProjectionFacades({candidates,values:checked.values.filter(r=>r.path!=='fixture/peer.ts')}),/Incomplete/);
  const invalid=checked.values.map(r=>r.path===path?{...r,js:r.js+'/* replacement */'}:r);
  assert.throws(()=>browserProjectionFacades({candidates,values:invalid}),/differs/);
});
test('a projection cannot expose a private or remapped binding, regain a stale initializer, or fork an existing owner',()=>{
  const options={declarations:['f'],exports:['f']};
  const hidden=inputs('function f(){return 1} export {f as other};',options);
  assert.equal(projectionFacadeCandidates(hidden).size,0);
  const extra=inputs('export function f(){return 1} function g(){return 2}',{declarations:['f','g'],exports:['f','g']});
  assert.equal(projectionFacadeCandidates(extra).size,0);
  const outer=inputs('const Date=class {}; export function f(){ return Date; }',options);
  assert.equal(projectionFacadeCandidates(outer).size,0);
  const imported=inputs("import {helper} from './helper.js'; export function f(){return helper()}",{
    ...options,imports:{'./helper.js':['helper']},specifiers:{'./helper.js':'../alternate.js'}});
  assert.equal(projectionFacadeCandidates(imported).size,0);
  const clean=inputs('export const f=()=>17;',options);
  assert.equal(projectionFacadeCandidates(clean).size,1);
  clean.generated.set(target,'const f=()=>18; export {f};');
  assert.equal(projectionFacadeCandidates(clean).size,0);
  const competing=inputs();competing.owners.set(path,'app/src/other.js');
  assert.equal(projectionFacadeCandidates(competing).size,0);
  const sibling=inputs();sibling.adapted[0].targets.push('app/src/manual.js');
  assert.equal(projectionFacadeCandidates(sibling).size,0);
  const duplicate=inputs();duplicate.adapted.push({...duplicate.adapted[0],path:'another.ts'});
  assert.equal(projectionFacadeCandidates(duplicate).size,0);
});

test('unmodified named value imports must resolve to the same artifact in both directories',async()=>{
  const p={declarations:['f'],exports:['f'],imports:{'./helper.js':['helper']}};
  const opts=inputs("import {helper} from './helper.js'; export function f(){return helper()};export const extra=true;",p);
  const helper='app/src/ported/fixture/helper.js',origin='fixture/helper.ts';
  opts.sources.set(origin,'export function helper(){return 42}');
  opts.owners.set(origin,helper);opts.generated.set(helper,'export function helper(){return 42}');
  const resolve=opts.resolve;opts.resolve=(spec,from)=>spec==='./helper.js'?origin:resolve(spec,from);
  const c=projectionFacadeCandidates(opts);
  assert.ok(c.has(path));
  const checked=await browserRuntimeLinks({...opts,roots:[path]});
  assert.ok(browserProjectionFacades({candidates:c,values:checked.values}).has(path));
  opts.owners.set(origin,'app/src/other/fixture/helper.js');
  assert.equal(projectionFacadeCandidates(opts).size,0);
});

// Keep the execution oracle separate from the source-only conversion. Opening
// either namespace first must run the original graph once, in ESM order.
test('Windows preserves old namespace keys, constructor/function/singleton identity, cyclic imports and eager initialization',{
  skip:process.platform!=='win32',
},async()=>{
  const {checked,row}=await linkedFixture();
  const symbol=Symbol.for(trace);
  for(const first of ['previous','whole']){
    const dir=await mkdtemp(join(tmpdir(),'projection-facade-'));
    const before=Object.getOwnPropertyDescriptor(globalThis,symbol);
    try{
      const observed=[];globalThis[symbol]=observed;
      await writeFile(join(dir,'package.json'),'{"type":"module"}');
      async function put(target,code){const file=join(dir,target);await mkdir(dirname(file),{recursive:true});await writeFile(file,code);}
      for(const item of checked.values)await put(item.target,item.js);
      await put(row.target,row.js);
      const old=pathToFileURL(join(dir,row.target)).href, whole=pathToFileURL(join(dir,canonical)).href;
      const initial=await import(first==='previous'?old:whole);
      const prior=first==='previous'?initial:await import(old);
      const current=first==='whole'?initial:await import(whole);
      const fresh=await import(pathToFileURL(join(dir,'app/src/client-modules/fixture/use.js')).href);
      assert.deepEqual(observed,['side','class']);assert.deepEqual(Object.keys(prior),['Cell','make','singleton']);
      assert.deepEqual(Object.keys(current),['Cell','fromPeer','make','singleton']);
      for(const n of Object.keys(prior))assert.equal(prior[n],current[n]);
      assert.equal(fresh.whole,current);assert.equal(await fresh.later(),current);
      assert.equal(current.fromPeer(),prior.Cell);assert.ok(prior.make() instanceof current.Cell);
      assert.equal(prior.Cell.mark,current.Cell.mark);
    }finally{
      if(before)Object.defineProperty(globalThis,symbol,before);else delete globalThis[symbol];
      await rm(dir,{recursive:true,force:true});
    }
  }
});

test('projection proofs replay only the original linker while later relative helpers retain their own ownership evidence',()=>{
  const row=(path,dependencies,projectChecked=false)=>({path,target:'app/src/'+path+'.js',runtimeLinks:{dependencies,bindings:[],projectChecked}});
  const early=row('early',[]),late=row('late',['early','prior'],true),prior={path:'prior',target:'app/src/prior.ts'};
  const manifest={browserValues:[early,prior,late],projectCheckedHelpers:[{path:'late'}]};
  assert.deepEqual(projectionLinkStage(manifest),[early]);
  assert.doesNotThrow(()=>browserProjectionFacades({candidates:new Map(),values:projectionLinkStage(manifest).map(r=>({...r,...r.runtimeLinks}))}));
  assert.throws(()=>projectionLinkStage({...manifest,projectCheckedHelpers:[]}),/project-checked browser dependency/);
  assert.throws(()=>projectionLinkStage({...manifest,browserValues:[early,prior]}),/Missing project-checked/);
  assert.throws(()=>projectionLinkStage({...manifest,browserValues:[early,prior,row('late',[])]}),/stage differs/);
  assert.throws(()=>projectionLinkStage({...manifest,browserValues:[row('early',['late']),prior,late]}),/Premature/);
});
