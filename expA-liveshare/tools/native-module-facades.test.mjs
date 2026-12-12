import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import test from 'node:test';
import {contracts} from './contracts.mjs';
import {partialScalarDeclarations} from './language.mjs';
import {nativeModuleFacades} from './native-module-facades.mjs';
import {scalarFunctions} from './scalar-functions.mjs';

function fixture(inputs,options={}) {
  const sources=new Map(Object.entries(inputs).map(([p,s])=>[p,Buffer.from(s)]));
  const regs={partialScalars:[],nativeContracts:[],scalarModules:[]};
  let i=0;
  for(const [path,bytes] of sources) {
    const source=bytes.toString(),module='m'+i++;
    const gitBlob=createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
    const identity={path,module,gitBlob};
    const finite=contracts(path,source);
    if(finite)regs.nativeContracts.push({...identity,types:finite.items.map(x=>x.name)});
    const scalars=scalarFunctions(path,source);
    if(scalars)regs.scalarModules.push({...identity,...scalars});
    const constants=partialScalarDeclarations(path,source);
    if(constants)regs.partialScalars.push({...identity,exports:constants.exports});
  }
  return {modules:nativeModuleFacades(sources,regs,options),regs,sources};
}
const owner='export const ON = true; export type Mode = "a" | "b"; export function echo(value:string):string{return value}';

test('whole-file Rust facades expose the original type, value, function and checked named/star chains',()=>{
  const {modules}=fixture({
    'owner.ts':owner,
    'local.ts':'import { ON, echo as say, type Mode } from "./owner.ts"; export { ON as yes, say, type Mode as State };',
    'star.ts':'export * from "./local.ts"; export { echo as original } from "./owner.ts";',
    'types.ts':'export type {Mode as Status} from "./owner.ts";',
    'bare.ts':'import "./owner.ts"; export const DONE = true;',
    'same.ts':'export * from "./local.ts"; export * from "./other.ts";',
    'other.ts':'export {ON as yes} from "./owner.ts";',
  });
  assert.equal(modules.size,7);
  const items=p=>modules.get(p).exports.map(e=>[e.name,e.kind,e.origin,e.local]).sort();
  assert.deepEqual(items('star.ts'),[
    ['State','type','owner.ts','Mode'],['original','function','owner.ts','echo'],
    ['say','function','owner.ts','echo'],['yes','constant','owner.ts','ON'],
  ].sort());
  assert.match(modules.get('star.ts').code,/pub use crate::contracts::m0::T_Mode as T_State;/);
  assert.match(modules.get('star.ts').code,/pub use crate::scalar_functions::m0::f_echo as f_original;/);
  assert.ok(modules.get('star.ts').declarations.some(x=>x.action==='star-export'&&x.name==='yes'));
  assert.deepEqual(modules.get('bare.ts').dependencies,['owner.ts']);
  assert.equal(modules.get('same.ts').exports.filter(e=>e.name==='yes').length,1);
  assert.deepEqual(items('types.ts'),[['Status','type','owner.ts','Mode']]);
});

test('unmapped declarations, runtime requests and ambiguous star exports prevent whole-file promotion',()=>{
  const {modules}=fixture({
    'good.ts':owner,
    'bad.ts':'export const ON = true; await startService();',
    'import.ts':'import "./bad.ts"; export const VALUE = "pure";',
    'missing.ts':'import "outside"; export const VALUE=true;',
    'forward.ts':'export { ON } from "./bad.ts";',
    'typeonly.ts':'import type {Anything} from "./bad.ts"; export const VALUE=true;',
    'unknown-type.ts':'export interface Row {payload: unknown}; export const ONE = true;',
    'unknown-forward.ts':'export {Unknown} from "./good.ts";',
    'initializer.ts':'const hidden = start(); export const PUBLIC = true;',
    'function.ts':'function privateWork(){start()} export const PUBLIC = true;',
    'declared.ts':'export declare const KEY:string; export const PURE = true;',
    'dual.ts':'export type {echo} from "./good.ts";',
    'module.ts':'declare module "other" {interface Row {x:1}} export const PURE=true;',
    'other.ts':'export const ON=false;',
    'ambiguous.ts':'export * from "./other.ts"; export * from "./good.ts";',
    'disambiguated.ts':'export * from "./other.ts"; export * from "./good.ts"; export {ON} from "./other.ts";',
    'left.ts':'export * from "./right.ts"; export const L=true;', 'right.ts':'export * from "./left.ts";',
    'attr.ts':'import {ON} from "./good.ts" with {type:"json"}; export {ON};',
    'override.ts':'import {ON} from "./good.ts"; const ON=false; export {ON};',
  });
  assert.deepEqual([...modules.keys()].sort(),['disambiguated.ts','good.ts','other.ts','typeonly.ts']);
});

test('facades close the augmentation and declaration digest boundaries',()=>{
  const {modules,sources,regs}=fixture({
    'owner.ts':'export type Mode="a"|"b"; export const SUB=true;',
    'relay.ts':'export {Mode as Exposed} from "./owner.ts";',
    'aug.ts':'export {}; declare module "./relay.ts" {interface Exposed {additional: string}}',
    'ordinary.ts':'export const OK=true;',
  });
  assert.deepEqual([...modules.keys()],['ordinary.ts']);
  sources.set('owner.ts',Buffer.from('export const SUB=sideEffect();'));
  assert.throws(()=>nativeModuleFacades(sources,regs),/stale facade registry source/);
});

test('runtime resolution checks a tracked JavaScript sibling and type-only default and namespace projections',()=>{
  const parts={'owner.ts':owner,'relay.ts':'export {ON} from "./owner.js";',
    'ns.ts':'export * as values from "./owner.ts";', 'only.ts':'export type * from "./owner.ts";'};
  assert.ok(fixture(parts).modules.has('relay.ts'));
  const {modules}=fixture(parts,{tracked:new Set([...Object.keys(parts),'owner.js'])});
  assert.deepEqual([...modules.keys()],['owner.ts']);
});
