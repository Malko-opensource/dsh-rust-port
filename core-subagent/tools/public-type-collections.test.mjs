import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync,mkdtempSync,mkdirSync,rmSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {publicTypeCompositions} from './public-type-compositions.mjs';
import {collectionProbe} from './public-type-collections-parity.mjs';

const build=(files,roots=Object.keys(files))=>publicTypeCompositions(new Map(Object.entries(files)),{},{candidates:new Set(roots)});
const family='export type Atom=null|boolean|number|string;export type Tree=Atom|readonly Tree[]|Node;export interface Node{readonly [prop:string]:Tree}';
test('templates retain string bounds, separate source parameters and expose the same concrete record owner',()=>{
  const files={'base.ts':'export interface Pair<K extends string,V>{kind:K; value:V};export type Echo<T extends string>=T;',
    'use.ts':'import type {Pair} from "./base.ts";export type A=Pair<string,number>;export interface Derived extends Pair<string,number>{label:string}'};
  const r=build(files),base=r.modules.get('base.ts'),derived=r.modules.get('use.ts');
  assert.equal(r.coverage.whole,2);const open=base.types.find(t=>t.name==='Pair'),instance=base.types.find(t=>t.instanceOf==='Pair');
  assert.deepEqual(open.parameters.map(p=>p.bound),['string','any']);assert.deepEqual(instance.fields.map(f=>f.rust),['crate::wire::WireText','f64']);
  assert.match(base.code,/pub type G_\w+ = crate::public_types::\w+::T_Pair<crate::wire::WireText, f64>/);
  assert.match(base.code,/as Y_Echo>::Output/);assert.match(base.code,/A_Echo<P_0: super::StringValue>/);
  assert.match(derived.code,/pub fn as_base/);assert.match(derived.code,/self\.as_base\(\).set_f_value\(value\)/);
  assert.match(r.support,/pub trait StringValue: string_only::Sealed/);
  assert.equal(build({...files,'use.ts':files['use.ts'].replaceAll('Pair<string,number>','Pair<number,number>')},['use.ts']).coverage.whole,0);
});
test('recursive records require owned indirection and a completed dependency cycle',()=>{
  const a='import type {B} from "./b.ts";export interface A{next?:B}';
  const b='import type {A} from "./a.ts";export interface B{nodes:readonly A[]}';
  const out=build({'a.ts':a,'b.ts':b});assert.equal(out.coverage.whole,2);
  assert.match(out.modules.get('a.ts').code,/MaybeMissing<crate::public_types::\w+::T_B>/);
  for(const fields of [';unavailable:NeverDefined',';call():void']){
    const bad=build({'a.ts':a.replace('next?:B','next?:B'+fields),'b.ts':b});
    assert.equal(bad.coverage.whole,0);
  }
  assert.equal(build({'r.ts':'export interface Bag{[key:string]:Bag}'}).coverage.whole,0);
  assert.equal(build({'r.ts':'export type A=B;export type B=A'}).coverage.whole,0);
});
test('recursive JSON aliases must point back to the same value and prove every primitive and readonly container',()=>{
  const out=build({'r.ts':family});assert.match(out.modules.get('r.ts').code,/pub type T_Tree = super::RecursiveValue/);
  assert.match(out.modules.get('r.ts').code,/pub type T_Node = super::ReadonlyDictionary<super::RecursiveValue>/);
  for(const b of [family.replace('readonly Tree[]','Tree[]'),family.replace('number|string','string'),family.replace('[prop:string]:Tree','[prop:string]:Atom')]){
    const m=build({'r.ts':b}).modules.get('r.ts');assert.doesNotMatch(m?.code??'',/T_Tree = super::RecursiveValue/);
  }
});
test('maps and nested union tags keep required keys, own undefined, and mutable versus readonly values',()=>{
  const files={'v.ts':'export type O={readonly en:string; readonly [key:string]:string}; export type L=string|O; export type D=Readonly<Record<string,unknown>>; export type Mutable=Record<string,unknown>;export type Tagged={op:"a";s:{k:"a"}}|{op:"a";s:{k:"b"}};export type Zero=0;export type Big=bigint;'};
  const r=build(files),m=r.modules.get('v.ts');assert.equal(r.coverage.whole,1);
  assert.match(m.code,/try_from_dictionary/);assert.match(m.code,/get_own\(&\[101,110\]\)/);
  assert.match(m.code,/ReadonlyDictionary<super::Unknown>/);assert.match(m.code,/Dictionary<super::Unknown>/);
  assert.match(m.code,/LiteralNumber<0x0000000000000000>/);
  assert.match(r.support,/Rc::ptr_eq\(a,b\)/);
  for(const bad of [files['v.ts'].replace('s:{k:"b"}','s:{k:"a"}'),files['v.ts'].replace('s:{k:"b"}','s?:{k:"b"}'),files['v.ts'].replace('readonly en:string','readonly en:"narrow"')]){
    assert.equal(build({'v.ts':bad}).coverage.whole,0);
  }
  assert.equal(build({'x.ts':'type Record<K,T>=string;export type X=Record<string,string>|string'}).coverage.whole,0);
});

test('Windows compares the pinned Inspector type graph and Host reply with native aliases, object identities and UTF-16 keys',{skip:process.platform!=='win32'},()=>{
  const manifest=JSON.parse(readFileSync(new URL('../upstream/translated.json',import.meta.url),'utf8'));
  const probe=collectionProbe(manifest),dir=mkdtempSync(join(tmpdir(),'native-template-'));
  try{
    mkdirSync(join(dir,'src'));writeFileSync(join(dir,'src','main.rs'),probe.source);
    const runtime=fileURLToPath(new URL('../runtime',import.meta.url)).replaceAll('\\','/');
    writeFileSync(join(dir,'Cargo.toml'),'[package]\nname="native_template_parity"\nversion="0.0.1"\nedition="2021"\n[dependencies]\nported-runtime={path='+JSON.stringify(runtime)+'}\nserde_json="1"\n');
    const r=spawnSync('cargo',['run','--quiet','--offline'],{cwd:dir,encoding:'utf8',timeout:240000});
    assert.equal(r.status,0,r.error?.message??r.stderr);assert.deepEqual(JSON.parse(r.stdout),probe.expected);
    writeFileSync(join(dir,'src','main.rs'),probe.invalid);
    const rejected=spawnSync('cargo',['check','--quiet','--offline'],{cwd:dir,encoding:'utf8',timeout:180000});
    assert.notEqual(rejected.status,0);assert.match(rejected.stderr,/StringValue|Sealed/);
  }finally{rmSync(dir,{recursive:true,force:true});}
});
