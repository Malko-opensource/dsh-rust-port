import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import test from 'node:test';
import ts from 'typescript';
import {contracts} from './contracts.mjs';
import {brandTypes} from './brand-types.mjs';
import {wireRecords} from './wire-records.mjs';
import {recordBodySupport,recordFunctionBodies} from './record-function-bodies.mjs';

function generate(files) {
  const sources=new Map(Object.entries(files).map(([p,s])=>[p,Buffer.from(s)]));
  const recordsOnWire=[],wireLayouts=new Map(),nativeContracts=[],branded=[],records=new Map(),finite=new Map(),brands=new Map();
  let idx=0;
  for(const [path,source] of Object.entries(files)){
    const module='m'+idx++,w=wireRecords(path,source),c=contracts(path,source);
    const gitBlob=createHash('sha1').update('blob '+Buffer.byteLength(source)+'\0').update(source).digest('hex');
    if(w){wireLayouts.set(path,w.fields);recordsOnWire.push({path,module,gitBlob,types:w.types});records.set(module,w.code);}
    if(c){nativeContracts.push({path,module,gitBlob,types:c.items.map(x=>x.name)});finite.set(module,c.code);}
    const b=brandTypes(path,source);
    if(b){branded.push({path,module,gitBlob,types:b.types});brands.set(module,b.types.map(v=>
      'pub enum B_'+v.name+' {} pub type T_'+v.name+' = ported_runtime::brand::Branded'+v.primitive+'<B_'+v.name+'>;').join('\n'));}
  }
  return {out:recordFunctionBodies(sources,{recordsOnWire,nativeContracts,branded},{wireLayouts}),records,finite,brands};
}
const types=[
  'import type {Branded} from "@deepseek-ai/dsh-brand"; export type Key = Branded<"Key">;',
  'export interface Row {title:string; count:number; enabled:boolean; alias?:string|null; fallback?:string; mode:"x"|"y";}',
  'export type Side = "left" | "right";',
].join('\n');
const logic=[
  'import type {Row, Side, Key} from "./types.ts";',
  'export function live(input:Row):boolean{return input.enabled && input.count > 0 && input.mode === "x"}',
  'export function marker(input:Row):string {return input.alias === undefined ? "missing" : input.alias === null ? "null" : "present"}',
  'export function prefer(input:Pick<Row,"alias"|"fallback">):string|undefined{return input.alias ?? input.fallback}',
  'export function text(input:Row):string{return input.title}',
  'export function side(s:Side):boolean{return s === "left"}',
  'export function shadowName(length:number,input:Row):number{return input.title.length+length}',
  'export function keyLength(key:Key):number{return key.length}',
].join('\n');

test('record function arguments and field reads match existing Rust records and finite domains',()=>{
  const {out}=generate({'types.ts':types,'logic.ts':logic});
  const r=out.get('logic.ts');
  assert.deepEqual(r.functions.map(f=>f.name),['live','marker','prefer','text','side','shadowName','keyLength']);
  assert.match(r.code,/p_input: &crate::wire_records::m0::T_Row/);
  assert.match(r.code,/p_s: &crate::contracts::m0::T_Side/);
  assert.match(r.code,/p_key: &crate::brands::m0::T_Key/);
  assert.match(r.code,/\.f_enabled/);
  assert.match(r.code,/MaybeMissing::Present/);
  assert.deepEqual(r.functions.find(f=>f.name==='prefer').params[0].projection,['alias','fallback']);
});

test('unavailable record types, optional/inherited reads, opaque calls and shadowed builtins stay pending',()=>{
  const r=generate({'types.ts':types,
    'logic.ts':[
      'import type {Row} from "./types.ts"; import { Math, undefined as undef } from "other";',
      'export function bad(r:Row):number{return Math.max(r.count,0)}',
      'export function none(r:Row):string{return r.alias}',
      'export function getter(r:Row):number{return r.valueOf()}',
      'export function missing(r:Row):string{return r.missingField}',
      'export function incomplete(r:Pick<Row,"title">):number{return r.count}',
      'export function proto(r:Row):string{return r.constructor.name}',
      'export function narrowed(r:Row):boolean { return r.alias !== null && r.alias.length > 0 }',
      'export function valid(r:Row):boolean{return r.alias === "a"}',
    ].join('\n'),
    'shadow.ts':'import type {Row} from "./types.ts"; const undefined = "alias"; export function ok(r:Row):boolean{return r.alias === undefined}',
    'hostile.ts':'export interface Hostile {toString?: string}; export function host(r:Hostile):boolean{return r.toString===undefined}',
    'dotted.ts':'export interface Inner {b?:string} export interface Test {"a.b"?:string;a:Inner} export function no(r:Test):string{return r["a.b"] !== undefined ? r.a.b : ""}',
    'shadow-type.ts':'import type {Row} from "./types.ts"; type Pick<A,B>=Row; export function host(r:Pick<Row,"title">):number{return r.count}',
    'unresolved.ts':'import type {Row} from "./other.ts"; export function x(r:Row):number{return r.count}',
  }).out;
  assert.deepEqual(r.get('logic.ts').functions.map(f=>f.name),['valid']);
  // The local string named undefined is a genuine string comparison.
  assert.match(r.get('shadow.ts').code,/C_undefined/);
  for(const p of ['hostile.ts','dotted.ts','shadow-type.ts','unresolved.ts'])assert.ok(!r.has(p));
});

test('Windows typed Rust compares with TypeScript on JSON-owned properties, presence, null and UTF-16', {
  skip:process.platform!=='win32',timeout:240000,
},async()=>{
  const {out,records,finite,brands}=generate({'types.ts':types,'logic.ts':logic});
  const tmp=mkdtempSync(join(tmpdir(),'record-bodies-'));
  try{
    const rust=fileURLToPath(new URL('../runtime',import.meta.url)).replaceAll('\\','/');
    writeFileSync(join(tmp,'Cargo.toml'),'[package]\nname="record_body_fixture"\nversion="0.0.1"\nedition="2021"\n[dependencies]\nported-runtime={path='+JSON.stringify(rust)+'}\nserde={version="1",features=["derive"]}\nserde_json="1"\n');
    const src=join(tmp,'src');mkdirSync(src);
    for(const [group,values]of [['wire_records',records],['contracts',finite],['brands',brands]]) {
      const d=join(src,group);mkdirSync(d);writeFileSync(join(d,'mod.rs'),[...values.keys()].map(n=>'pub mod '+n+';').join('\n'));
      for(const [n,code]of values)writeFileSync(join(d,n+'.rs'),code);
    }
    const d=join(src,'record_functions');mkdirSync(d);writeFileSync(join(d,'mod.rs'),'mod value;pub mod m;');
    writeFileSync(join(d,'value.rs'),recordBodySupport());writeFileSync(join(d,'m.rs'),out.get('logic.ts').code);
    writeFileSync(join(src,'main.rs'),[
      'pub use ported_runtime::{wire,scalar_ops,scalar_pattern,named_wire_record,wire_choices};',
      'mod wire_records;mod contracts;mod brands;mod record_functions;use record_functions::m::*;',
      'fn main(){let rows:Vec<Box<serde_json::value::RawValue>>=serde_json::from_reader(std::io::stdin().lock()).unwrap();',
      'let out:Vec<_>=rows.into_iter().map(|raw|{ let r:wire_records::m0::T_Row=serde_json::from_str(raw.get()).unwrap();',
      'let prefer=match f_prefer(&r){wire::MaybeMissing::Missing=>serde_json::Value::Null,wire::MaybeMissing::Present(x)=>serde_json::json!(x)};',
      'let left:contracts::m0::T_Side=serde_json::from_str("\\"left\\"").unwrap();',
      'let key=brands::m0::T_Key::new(r.f_title.clone());',
      'serde_json::json!([f_live(&r),f_marker(&r),prefer,f_text(&r),f_side(&left),f_shadowName(2.0,&r),f_keyLength(&key)])}).collect();',
      'println!("{}",serde_json::to_string(&out).unwrap());}',
    ].join('\n'));
    const rows=[{}, {alias:null},{fallback:'fallback'}, {alias:'',fallback:'ignored'}, {alias:'\ud800'}, {alias:null,fallback:'\0😃'}]
      .map((o,i)=>({title:i===0?'\udfff':'a🦉',count:i-2,enabled:i%2===0,mode:i%2?'y':'x',...o}));
    const js=ts.transpileModule(logic,{compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ESNext}}).outputText;
    const original=await import('data:text/javascript;base64,'+Buffer.from(js).toString('base64'));
    const units=v=>v===undefined?null:Array.from({length:v.length},(_,i)=>v.charCodeAt(i));
    const expected=rows.map(r=>[original.live(r),units(original.marker(r)),units(original.prefer(r)),units(original.text(r)),original.side('left'),original.shadowName(2,r),original.keyLength(r.title)]);
    const run=spawnSync('cargo',['run','--quiet','--offline'],{cwd:tmp,input:JSON.stringify(rows),encoding:'utf8',timeout:200000});
    assert.equal(run.status,0,run.error?.message??run.stderr);assert.deepEqual(JSON.parse(run.stdout),expected);
  }finally{rmSync(tmp,{recursive:true,force:true});}
});

