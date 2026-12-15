import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {errorCatalog,harnessPath} from './error-classes.mjs';
import {nativeErrorFacades} from './native-error-facades.mjs';

const path=name=>'sample/src/'+name+'.ts';
const harness=readFileSync(new URL('../upstream/adapters/'+harnessPath,import.meta.url));
const parent="export class Same extends Error { constructor(message:string, options?:ErrorOptions){ super(message,options);this.name=new.target.name } }";
const original={
  left:"export const CODES=['one','two'] as const;"+parent,
  right:parent,
  barrel:"export {Same as Original,CODES} from './left.js';",
  child:"import {Original as Alias} from './barrel.js'; export class Child extends Alias {}",
  api:"export {Child as Public} from './child.js';export {Original as Parent,CODES as codes} from './barrel.js';export type {Same as Other} from './right.js';",
};
function compile(files,packages=new Map(),additional=[]) {
  const sources=new Map([[harnessPath,harness],...additional,...Object.entries(files).map(([key,raw])=>[path(key),Buffer.from(raw)])]);
  const rows=errorCatalog([...sources.keys()],sources,packages).modules.map(row=>{
    const input=sources.get(row.path);
    return {...row,gitBlob:createHash('sha1').update('blob '+input.length+'\0').update(input).digest('hex')};
  });
  const options={packages,eligible:new Set(sources.keys()),tracked:sources};
  return {sources,rows,options,...nativeErrorFacades(sources,{errorModules:rows},options)};
}

test('one class descriptor and one literal cell survive named import and export aliases',()=>{
  const {modules,rows}=compile(original);
  const api=modules.get(path('api')),left=rows.find(r=>r.path===path('left')),child=rows.find(r=>r.path===path('child'));
  assert.ok(api);
  assert.deepEqual(child.classes[0].baseBinding,{specifier:'./barrel.js',target:path('barrel'),name:'Original',packageEntries:[]});
  assert.match(child.code,new RegExp('C_Child: NativeErrorConstructor[\\s\\S]*?&super::'+left.module+'::C_Same'));
  assert.match(api.rust,new RegExp('pub use crate::error_classes::'+left.module+'::C_Same as C_Parent;'));
  assert.match(api.rust,new RegExp('pub use crate::error_classes::'+left.module+'::Same as f_Parent;'));
  assert.match(api.rust,/T_Same as T_Other/);
  assert.doesNotMatch(api.rust,/as C_Other/);
  assert.deepEqual(api.initializers.map(v=>[v.origin,v.local]),[[path('left'),'CODES']]);
  assert.ok(api.exports.some(v=>v.name==='Public'&&v.kind==='constructor'&&v.origin===path('child')));
  assert.ok(api.runtimeImports.every(edge=>edge.target!==path('right')));
});

test('missing, effectful, cyclic or ambiguous runtime edges retain pending owners',()=>{
  const effects=compile({...original,barrel:original.barrel+"import './effect.js';",effect:'export const boot=Date.now();'});
  assert.ok(effects.rows.some(r=>r.path===path('child')));
  assert.equal(effects.modules.has(path('child')),false);
  assert.equal(effects.modules.has(path('api')),false);
  for(const code of [
    "export * from './left.js';export * from './right.js';",
    "export {Original} from './barrel.js';",
    "export type {Same as Original} from './left.js';",
    "export {Missing as Original} from './left.js';",
  ]){
    const result=compile({...original,barrel:code});
    assert.equal(result.modules.has(path('child')),false);
    assert.equal(result.rows.some(r=>r.path===path('child')),false);
  }
  const ambiguous=compile({...original,left:"export class Original extends Error {}",right:"export class Original extends Error {}",
    barrel:"export * from './left.js';export * from './right.js';"});
  assert.equal(ambiguous.rows.some(r=>r.path===path('child')),false);
  const cycle=compile({...original,left:original.left+"import './barrel.js';"});
  assert.equal(cycle.modules.has(path('barrel')),false);
});

test('unmodeled siblings, reassignment, static class initialization and stale owners never close',()=>{
  for(const extra of ['export const pending=new Map();','Same=class extends Error {};','export class Side { static initialized=Date.now() }']){
    const {modules}=compile({...original,left:original.left+extra});
    assert.equal(modules.has(path('api')),false);
  }
  const {sources,rows,options}=compile(original);
  sources.set(path('left'),Buffer.from(parent));
  assert.throws(()=>nativeErrorFacades(sources,{errorModules:rows},options),/Stale native Error owner/);
});

test('closed literals initialize dependencies once in original ESM evaluation order',()=>{
  const {modules}=compile({...original,right:"export const ALSO=['x'] as const;"+parent,
    facade:"export {ALSO as two} from './right.js';export {CODES as first,Same as Base} from './left.js';export {CODES as again} from './barrel.js';"});
  const result=modules.get(path('facade'));
  assert.deepEqual(result.initializers.map(v=>[v.origin,v.local]),[[path('right'),'ALSO'],[path('left'),'CODES']]);
  assert.deepEqual(result.exports.filter(v=>v.name==='first'||v.name==='again').map(v=>v.rust),Array(2).fill(result.exports.find(v=>v.name==='first').rust));
});

test('runtime package exports and the class declaration must agree',()=>{
  const files={...original,child:"import {Same as Parent} from '@example/pkg';export class Child extends Parent {}"};
  const sources=[['pkg/src/index.ts',Buffer.from(parent)],['pkg/src/other.ts',Buffer.from(parent)]];
  const entries=runtime=>new Map([['@example/pkg',{root:'pkg',exports:{'.':{types:'./lib/types/index.d.ts',default:runtime}}}]]);
  const good=compile(files,entries('./src/index.ts'),sources);
  assert.equal(good.rows.find(r=>r.path===path('child')).classes[0].baseOwner,'pkg/src/index.ts');
  assert.ok(good.modules.has(path('child')));
  const different=compile(files,entries('./src/other.ts'),sources);
  assert.equal(different.rows.some(r=>r.path===path('child')),false);
  assert.equal(different.modules.has(path('child')),false);
});
