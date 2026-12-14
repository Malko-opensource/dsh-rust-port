import test from 'node:test';
import assert from 'node:assert/strict';
import {posix} from 'node:path';
import {root} from './convert.mjs';
import {browserRuntimeLinks} from './browser-runtime-links.mjs';

test('eager imports, reexports and lazy imports share an emitted implementation with a checked ESM namespace',async()=>{
  const canonical='app/src/gateway/fixture/base.js';
  const sources=new Map(Object.entries({
    'a/use.ts':"import {value} from '@fixture/base'; export const now=value; export async function later(){return (await import('./alias.ts')).again;}",
    'a/alias.ts':"export {value as again} from '@fixture/base';",
    'a/wrong.ts':"import {missing} from '@fixture/base'; export const v=missing;",
    'a/host.ts':"export const v=process.env.HOME;",
    'a/open.ts':"export async function f(name:string){return import(name);}",
  }));
  const owners=new Map([['a/base.ts',canonical]]),generated=new Map([
    [canonical,'export const value=41;'],
    [canonical.replace('.js','.d.ts'),'export declare const value:number; export declare const missing:number;'],
  ]);
  const resolve=(spec,path)=>spec==='@fixture/base'?'a/base.ts':posix.join(posix.dirname(path),spec);
  const run=()=>browserRuntimeLinks({root,sources,roots:sources.keys(),owners,resolve,generated});
  const result=await run();
  assert.deepEqual(result.values.map(r=>r.path).sort(),['a/alias.ts','a/use.ts']);
  const entry=result.values.find(r=>r.path==='a/use.ts');
  assert.match(entry.js,/await import\("\.\/alias\.js"\)/);
  assert.equal(entry.bindings[0].target,canonical);
  assert.equal(result.failures.get('a/wrong.ts').reason,'es-module-link');
  generated.delete(canonical);
  assert.deepEqual((await run()).values,[]);
});

test('named projections retain identity and namespace or mixed imports require a complete owner',async()=>{
  const target='app/src/ported/projected.js',base='a/original.ts';
  const sources=new Map(Object.entries({
    'a/good.ts':"export {helper as alias} from './original.ts';",
    'a/namespace.ts':"import * as ns from './original.ts'; export const names=Object.keys(ns);",
    'a/mixed.ts':"import {helper} from './original.ts'; export {helper}; export async function inspect(){return import('./original.ts');}",
    [base]:'export const helper=1;export const other=2;',
  }));
  const projections=new Map([[base,{target,names:new Set(['helper'])}]]);
  const inputs={root,sources,roots:sources.keys(),owners:new Map(),projections,generated:new Map([[target,'export const helper=1;']]),
    blocked:new Set([base]),resolve:(spec,path)=>posix.join(posix.dirname(path),spec)};
  const result=await browserRuntimeLinks(inputs);
  assert.deepEqual(result.values.map(r=>r.path),['a/good.ts']);
  assert.deepEqual(result.values[0].bindings,[{specifier:'./original.ts',path:base,target,names:['helper']}]);
});

test('empty type-only modules enter the shipped graph only with a checked surface or an actual importer',async()=>{
  const {requiredBrowserValues}=await import('./browser-runtime-links.mjs');
  const row=(path,runtime,whole,dependencies=[])=>({path,whole,runtimeLinks:{runtime,dependencies}});
  const rows=[row('main',true,false,['used']),row('used',false,false),row('typed',false,true),row('unproven',false,false)];
  assert.deepEqual([...requiredBrowserValues(rows)].sort(),['main','typed','used']);
});

test('the pinned TypeScript checker can prove a default argument whose type narrows after erasure',async()=>{
  const path='scope/choose.ts',sources=new Map([[path,"export function choose(x: string | number=0): string | number { return x } export const a=choose('one');"]]);
  const result=await browserRuntimeLinks({root,sources,roots:[path],owners:new Map(),generated:new Map(),resolve:()=>undefined});
  assert.equal(result.values.length,1);
  assert.equal(result.values[0].checkedOriginal,true);
  sources.set(path,"export function choose(x: number=0): number { return x } export const a=choose('one');");
  assert.deepEqual((await browserRuntimeLinks({root,sources,roots:[path],owners:new Map(),generated:new Map(),resolve:()=>undefined})).values,[]);
});

test('a checked public type can restore a union lost from the actual imported JavaScript consumer',async()=>{
  const base='scope/lib.ts', path='scope/use.ts', target='app/src/ported/fixture/lib.js';
  const declaration='app/src/gateway/declarations/fixture/lib.d.ts';
  const sources=new Map([[path,"import {label} from 'fixture'; export function choose(x:string|number=0){return label(x)} export const first=choose('one');"]]);
  const inputs={root,sources,roots:[path],resolve:spec=>spec==='fixture'?base:undefined,
    owners:new Map([[base,target]]),generated:new Map([[target,'export const label=x=>String(x);'],
      [declaration,'export declare function label(x:string|number):string;']]),
    publicTypes:{anchors:new Map([[base,declaration]]),resolve:spec=>spec==='fixture'?base:undefined}};
  const accepted=await browserRuntimeLinks(inputs);
  assert.deepEqual(accepted.values[0]?.publishedCheck.imports,[{specifier:'fixture',origin:base,target:declaration}]);
  inputs.generated.set(declaration,'export declare function label(x:number):string;');
  assert.equal((await browserRuntimeLinks(inputs)).values.length,0);
});

test('a dynamic importer retains its stylesheet requirement until the async chunk owns metadata',async()=>{
  const css='a/view.module.css',target='app/src/client-modules/a/view.module.css.js';
  const sources=new Map([['a/now.ts',"import style from './view.module.css'; export const current=style.tag;"],
    ['a/later.ts',"export const load=()=>import('./now.ts');"]]);
  const result=await browserRuntimeLinks({root,sources,roots:sources.keys(),owners:new Map([[css,target]]),stylePaths:new Set([css]),
    generated:new Map([[target,"export default {tag:'tag'};"]]),resolve:(spec,path)=>posix.join(posix.dirname(path),spec)});
  assert.deepEqual(result.values.map(r=>r.path),['a/now.ts']);
  assert.equal(result.failures.get('a/later.ts').reason,'deferred-stylesheet');
});
