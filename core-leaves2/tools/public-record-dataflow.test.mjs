import assert from 'node:assert/strict';
import test from 'node:test';
import {publicTypeCompositions} from './public-type-compositions.mjs';
import {publicRecordConsumers} from './public-record-consumers.mjs';
import {dataflowOriginals} from './public-record-dataflow-parity.mjs';

const roles='declare const role:unique symbol;export type Id<K extends string>=string&{readonly [role]:K};';
const model='import type {Id} from "./roles.ts";export type Token=Id<"token">;';
const guard='import type {Id} from "./roles.ts";export function guard<K extends string>(v:string,msg:string):Id<K>{if(v.length===0||v.length>4){throw new Error(`bad ${msg}`)}return v as Id<K>}';
const wrapper='import {validator} from "./barrel.ts";import type {Token} from "./model.ts";export function token(s:string):Token{return validator<"token">(s,"label")}';
const barrel='export {guard as validator} from "./guard.ts";';
const input={'roles.ts':roles,'model.ts':model,'guard.ts':guard,'barrel.ts':barrel,'consumer.ts':wrapper};
function build(fixture){
 const sources=new Map(Object.entries(fixture)),types=publicTypeCompositions(sources,{});
 return publicRecordConsumers(sources,types);
}
function contains(result,path,name){return !!result.modules.get(path)?.functions.some(f=>f.name===name);}
test('nominal type roles and runtime import bindings must both reach their original declaration',()=>{
  const out=build(input),f=out.modules.get('consumer.ts').functions.find(f=>f.name==='token');
  assert.deepEqual(f.bindings,[{local:'validator',path:'guard.ts',name:'guard'}]);
  assert.deepEqual(f.dependencies,['barrel.ts','guard.ts','model.ts','roles.ts']);
  const rows=[...out.modules].map(([path,m])=>({path,functions:m.functions}));const fx=dataflowOriginals(rows,r=>Buffer.from(input[r.path]))('consumer.ts','token');
  assert.equal(fx('\ud800'),'\ud800');assert.throws(()=>fx('12345'),/^Error: bad label$/);
  for(const [path,source]of [
    ['consumer.ts',wrapper.replace('import {validator}','import type {validator}')],
    ['consumer.ts',wrapper.replace('import {validator}','import {type validator}')],
    ['consumer.ts',wrapper.replace('token(s:string)','token(validator:string)')],
    ['consumer.ts',wrapper.replace('<"token">','<"other">')],
    ['barrel.ts',barrel.replace('export {','export type {')],
    ['barrel.ts',barrel.replace('export {guard','export {type guard')],
    ['guard.ts',guard+'const {Error}=foreign;'],
    ['guard.ts',guard+'if (condition) {var Error=foreign}'],
    ['guard.ts',guard+'guard=foreign;'],
  ])assert.ok(!contains(build({...input,[path]:source}),'consumer.ts','token'),source);
});
test('array mapping snapshots length, reads each current own slot and forwards callback rejection',()=>{
 const types='export interface Item{val:string}export interface List{items:readonly Item[]}';
 const src='import type {List} from "./model.ts";export function rebuild(v:List,cb:(s:string)=>string):List{return {items:v.items.map(it=>({val:cb(it.val)}))}}';
 const compile=s=>build({'model.ts':types,'consumer.ts':s}).modules.get('consumer.ts');
 const m=compile(src);assert.deepEqual(m.functions.map(f=>f.name),['rebuild']);assert.match(m.rust,/slot_length\(\).*slot\(/s);assert.match(m.rust,/FlowFailure::Callback/);
 for(const other of [src.replace('it.val','foreign(it.val)'),src.replace('map(it','filter(it'),src.replace('it=>','v=>'),src.replace('cb(it.val)','cb?.(it.val)'),src.replace('v.items.map(it=>({val:cb(it.val)}))','rebuild(v,cb).items')])assert.equal(compile(other),undefined,other);
});
test('record construction preserves field provenance and rejects unresolved or stack-recursive calls',()=>{
 const types='export interface RecordValue{a:string;child?:RecordValue|undefined}';
 const src='import type {RecordValue} from "./model.ts";export function copy(v:RecordValue):RecordValue{const {child,...rest}=v;return {...rest,...(child===undefined?{}:{child})}}';
 const fixture={'model.ts':types,'consumer.ts':src};
 const m=build(fixture).modules.get('consumer.ts');assert.equal(m.functions[0].kind,'record-transform');assert.match(m.rust,/MaybeUndefined::Value/);assert.equal(m.whole,false);
 for(const other of [src.replace('{child})','{child:copy(child)})'),src.replace('...rest','...other'),src.replace('child===undefined','child==null')])assert.ok(!contains(build({...fixture,'consumer.ts':other}),'consumer.ts','copy'),other);
});
test('dictionary lowering distinguishes own membership, value and descriptor flags',()=>{
 const own='export function own<T>(x:Record<string,T>,k:string,v:T):void{Object.defineProperty(x,k,{value:v,enumerable:true,writable:true,configurable:true})}';
 const get='export function opt<T>(x:Record<string,unknown>,k:string,p:string,read:(v:unknown,path:string)=>T):T|undefined{return Object.hasOwn(x,k)?read(x[k],`${p}.${k}`):undefined}';
 const f=build({'data.ts':own+'\n'+get}).modules.get('data.ts');assert.deepEqual(f.functions.map(f=>f.name),['own','opt']);assert.match(f.rust,/get_own/);
 for(const src of [own.replace('configurable:true','configurable:false'),own.replace('value:v','value:x'),get.replace('Object.hasOwn(x,k)','k in x'),get.replace('x[k]','x[p]')])assert.equal(build({'data.ts':src}).modules.size,0,src);
});
