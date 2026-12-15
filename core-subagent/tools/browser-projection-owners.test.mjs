import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {posix} from 'node:path';
import ts from 'typescript';
import {browserDeclarations} from './browser-declarations.mjs';
import {browserProjectionOwners,projectionRequestNames} from './browser-projection-owners.mjs';

const target='app/src/a.js', other='app/src/b.js';
const projection=(names,to=target)=>({declarations:names,exports:names,target:to});
function build(files,adapted,{owners=new Map(),generated=new Map(),alter=()=>{}}={}){
  const sources=new Map(Object.entries(files));
  for(const {path,projection:p}of adapted){
    const tree=ts.createSourceFile(path,sources.get(path),ts.ScriptTarget.ESNext,true);
    if(!generated.has(p.target))generated.set(p.target,browserDeclarations(tree,p));
  }
  alter(generated);
  return browserProjectionOwners({sources,adapted,generated,owners,resolve:(spec,path)=>spec.startsWith('.')?posix.join(posix.dirname(path),spec):undefined});
}

test('only exact named JS import and re-export requests may bind partial owners',()=>{
  const requests=[
    ['import { a as local,b } from "./p";',['a','b']],
    ['export { a as renamed } from "./p";',['a']],
    ['export * from "./p";',undefined],['export * as p from "./p";',undefined],
    ['import * as p from "./p";',undefined],['import {} from "./p";',undefined],
    ['import p from "./p";',undefined],['import {default as p} from "./p";',undefined],
    ['import "./p";',undefined],['import type {a} from "./p";',undefined],['import("./p");',undefined],
    ['import {a} from "./p" with {type:"json"};',undefined],
  ];
  for(const [code,answer]of requests){
    const stmt=ts.createSourceFile('entry.ts',code,ts.ScriptTarget.ESNext,true).statements[0];
    assert.deepEqual(projectionRequestNames(ts.isExpressionStatement(stmt)?stmt.expression:stmt),answer,code);
  }
});
test('projected functions and classes retain lexical source bindings and exact public export names',()=>{
  const files={'a.ts':'function internal(){return 3} export function read(){return internal()} export class Stable{ field=Date.now() } function privateValue(){return 1} export {privateValue as renamed};'};
  const p=projection(['read','internal','Stable','privateValue']);
  const m=build(files,[{path:'a.ts',projection:p}]).get('a.ts');
  assert.deepEqual([...m.names],['read','Stable']);assert.deepEqual(m.dependencies,[]);
  const shadow={'a.ts':'const Map={x:1}; export function getMap(){return Map}'};
  assert.equal(build(shadow,[{path:'a.ts',projection:projection(['getMap'])}]).size,0);
  assert.equal(build(files,[{path:'a.ts',projection:p}],{alter:g=>g.set(target,g.get(target).replace('return 3','return 4'))}).size,0);
});
test('transitive static edges include harmless cycles and reject any eager initialization or invalid binding',()=>{
  const p=[{path:'a.ts',projection:projection(['pick'])}];
  const files={'a.ts':'export {continued} from "./b.ts";export function pick(){return 1}',
    'b.ts':'import {pick} from "./a.ts"; export {other} from "./c.ts"; export function continued(){return pick()}',
    'c.ts':'export const other=[{ok:true}];'};
  assert.deepEqual(build(files,p).get('a.ts').dependencies,['b.ts','c.ts']);
  for(const init of ['run();','const state=new Set();','class C {static EMPTY=1}','class C{static{sideEffect()}}',
    'class C extends provider(){}','class C{[sideEffect()](){}}','const x={...other};','import "./missing.ts";',
    'import {missing} from "./a.ts";','const there=other;','export const it=await 1;']){
    assert.equal(build({...files,'c.ts':files['c.ts']+init},p).size,0,init);
  }
  const ambiguous={...files,'b.ts':'export * from "./c.ts";export * from "./d.ts";','c.ts':'export const continued=0','d.ts':'export const continued=1'};
  assert.equal(build(ambiguous,p).size,0);
});
test('retained imports and existing generated consumers must see the same emitted module and exported value',()=>{
  const files={'a.ts':'import {b} from "./b.ts";export function a(){return b()}','b.ts':'export function b(){return 2}'};
  const p={...projection(['a']),imports:{'./b.ts':['b']},specifiers:{'./b.ts':'./b.js'}};
  const adapters=[{path:'a.ts',projection:p},{path:'b.ts',projection:projection(['b'],other)}];
  assert.deepEqual([...build(files,adapters).keys()],['a.ts','b.ts']);
  const whole=new Map([['b.ts','app/src/other-b.js']]);
  assert.equal(build(files,adapters,{owners:whole}).size,0);
  const full=new Map([['b.ts',other]]);
  const absent=new Map([[other,'export function different(){}']]);
  assert.equal(build(files,[adapters[0]],{owners:full,generated:absent}).size,0);
  const shadowOwner=new Map([['app.ts','app/src/app.js']]);
  const wholeSources={...files,'app.ts':'import {a as use} from "./a.ts"; export const useAgain=use'};
  const wrong=new Map([['app/src/app.js','import {a as use} from "./duplicate.js"; export const useAgain=use;']]);
  assert.equal(build(wholeSources,adapters,{owners:shadowOwner,generated:wrong}).has('a.ts'),false);
  wrong.set('app/src/app.js','import {a as use} from "./a.js"; export const useAgain=use;');
  assert.equal(build(wholeSources,adapters,{owners:shadowOwner,generated:wrong}).has('a.ts'),true);
});
test('declaration-only and conditional package alternatives cannot certify a runtime dependency',()=>{
  const src='export {helper} from "pkg/sub";export function pick(){return 4}';
  const path='app.ts',dep='packages/pkg/src/helper.ts',sources=new Map([[path,src],[dep,'export function helper(){}']]);
  const p=projection(['pick']),adapted=[{path,projection:p}],generated=new Map([[p.target,browserDeclarations(ts.createSourceFile(path,src,ts.ScriptTarget.Latest,true),p)]]);
  const check=entry=>browserProjectionOwners({adapted,sources,generated,resolve:()=>dep,
    packages:new Map([['pkg',{root:'packages/pkg',exports:{'./sub':entry}}]]),paths:{'pkg/sub':[dep]}});
  assert.equal(check({types:'./lib/types/helper.d.ts'}).size,0);
  assert.equal(check({types:'./lib/types/helper.d.ts',browser:'./src/browser.ts',default:'./src/helper.ts'}).size,0);
  assert.deepEqual(check({types:'./lib/types/helper.d.ts',default:'./lib/types/helper.js'}).get(path).dependencies,[dep]);
});

test('pinned browser crypto projection matches its public declarations; eager static factory in values re-export blocks it',()=>{
  const read=p=>readFileSync(new URL('../'+p,import.meta.url)),rows=JSON.parse(read('tools/adapter-map.json'));
  const crypt='packages/util/crypto/src/index.ts',values='packages/util/values/src/index.ts',partial='packages/util/values/src/partial-json.ts';
  const adapted=rows.filter(r=>r.path===crypt||r.path===values);
  const sources=new Map(adapted.map(r=>[r.path,read('upstream/adapters/'+r.path)]));
  sources.set(partial,read('upstream/gateway-declarations/'+partial));
  const generated=new Map(adapted.map(r=>[r.projection.target,read(r.projection.target)]));
  const result=browserProjectionOwners({adapted,sources,generated,resolve:(spec,path)=>posix.join(posix.dirname(path),spec)});
  assert.deepEqual([...result.keys()],[crypt]);
  assert.deepEqual([...result.get(crypt).names],['bytesToBase64','randomUUID']);
});

