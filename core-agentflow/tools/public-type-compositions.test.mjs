import test from 'node:test';
import './public-type-projections.test.mjs';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import ts from 'typescript';
import {wireModuleId} from './wire-catalog.mjs';
import {publicTypeCompositions} from './public-type-compositions.mjs';

const provider=[
  'type Frozen<V> = V extends object ? { readonly [P in keyof V]: Frozen<V[P]> } : V;',
  'export interface Read<T> { current(): Frozen<T> }',
  'export function binder<T>(initial:T){let now=initial;return {current:()=>now,update:(v:T)=>{now=v}}}',
].join('\n');
const config=[
  'import type {Lens} from "./barrel.ts";',
  'export interface Limits { readonly min:number; text?: string | undefined }',
  'export interface Config { selected:Lens<Limits>; value:Lens<string|undefined>; numbers:number[]; readonlyNumbers:readonly number[] }',
].join('\n');
const support={'provider.ts':provider,'barrel.ts':'export type {Read as Lens} from "./provider.ts"','config.ts':config};
const hash=t=>{const b=Buffer.from(t);return createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');};
const build=(rows,candidates=Object.keys(rows),reg={})=>publicTypeCompositions(new Map(Object.entries(rows)),reg,{candidates:new Set(candidates)});
const nominal='declare const family:unique symbol; export type Nom<X extends string>=string & {readonly [family]:X}';
test('mutable, optional, readonly, sparse array, nominal and frozen record shapes remain distinct',()=>{
  const r=build(support,['config.ts']);
  assert.deepEqual(r.methods,['current']);assert.equal(r.modules.size,1);
  const m=r.modules.get('config.ts');assert.equal(m.whole,true);
  assert.match(m.code,/Reader<super::M_current, super::Snapshot<crate::public_types::\w+::F_Limits>>/);
  assert.match(m.code,/MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>/);
  assert.match(m.code,/pub fn set_f_numbers/);assert.doesNotMatch(m.code,/pub fn set_f_min/);
  assert.match(m.code,/super::ReadonlyArray<f64>/);assert.match(m.code,/super::NativeArray<f64>/);
  assert.match(r.support,/fn same_snapshot/);assert.match(r.support,/Rc<dyn Fn\(\)->Result<T,Thrown>>/);
});
test('the rule checks binders, recursive mapped keys, live receiver, and merged augmentations in the pinned source',()=>{
  for(const changed of [
    provider.replace('readonly [P','[P'),provider.replace('V[P]','P'),provider.replace('keyof V','string'),provider.replace(': V;',': boolean;'),
    provider.replace('current()', 'current(x:string)'),provider.replace('current()', 'current?()'),
    provider.replace('interface Read<T>', 'interface Read<T extends string>'),
  ])assertUnavailable(build({...support,'provider.ts':changed},['config.ts']));
  function assertUnavailable(r){
    assert.equal(r.coverage.whole,0);
    assert.deepEqual(r.modules.get('config.ts')?.types.map(t=>t.name),['Limits']);
  }
  assertUnavailable(build({...support,'augment.ts':'export {}; declare module "./provider.ts" { interface Read<T> { close():void } }'},['config.ts']));
  assertUnavailable(build({...support,'barrel.ts':'export * from "./provider.ts";export * from "./different.ts"','different.ts':provider},['config.ts']));
  const side=build({...support,'config.ts':'import "./side.ts";'+config},['config.ts']);
  assert.equal(side.coverage.whole,0);assert.deepEqual(side.modules.get('config.ts').types.map(t=>t.name).sort(),['Config','Limits']);
});
test('generic nominal aliases share markers only for the same unique-symbol declaration and label',()=>{
  const r=build({'a.ts':nominal,'other.ts':nominal,'mid.ts':'import type {Nom} from "./a.ts"; export type Label<P extends string>=Nom<P>',
    'use.ts':'import type {Label} from "./mid.ts";import type {Nom} from "./a.ts";import type {Nom as Other} from "./other.ts";export type A=Label<"k">;export type B=Nom<"k">;export type C=Other<"k">;export type D=Nom<"p">'},['use.ts']);
  const m=r.modules.get('use.ts');
  assert.equal(r.markers.length,3);const aliases=[...m.code.matchAll(/pub type T_[ABCD] = crate::brand::BrandedString<super::(B_[0-9a-f]+)>/g)].map(x=>x[1]);
  assert.equal(aliases.length,4);assert.equal(aliases[0],aliases[1]);assert.notEqual(aliases[1],aliases[2]);assert.notEqual(aliases[0],aliases[3]);
  const bad=build({'a.ts':nominal.replace('unique symbol','symbol'),'use.ts':'import type {Nom} from "./a.ts"; export type A=Nom<"k">'},['use.ts']);
  assert.equal(bad.modules.size,0);
});
test('merged inherited properties and indexed optional types must retain one proven source shape',()=>{
  const sources={'x.ts':[
    'interface Left {readonly id:string; val?:number}',
    'interface Right {readonly id:string; on:boolean}',
    'export interface Both extends Left,Right { readonly s:string }',
    'export type Projected=Left["val"];',
  ].join('\n')};
  const m=build(sources).modules.get('x.ts');
  assert.equal(m.types.find(x=>x.name==='Both').fields.filter(f=>f.name==='id').length,1);
  assert.match(m.code,/T_Projected = super::MaybeUndefined<f64>/);
  for(const v of ['readonly id:number','id:string','readonly id?:string']){
    const x=sources['x.ts'].replace('readonly id:string; on:',v+'; on:');
    const out=build({'x.ts':x});assert.equal(out.coverage.whole,0);assert.deepEqual(out.modules.get('x.ts').types.map(t=>t.name),['Projected']);
  }
  const value='export const LOW="A";export const HIGH="\\ud800";export type Code=typeof LOW|typeof HIGH';
  const row={path:'x.ts',module:'original',gitBlob:hash(value)};
  const result=build({'x.ts':value},['x.ts'],{rust:[row]}),full=result.modules.get('x.ts');
  assert.equal(full.values.length,2);assert.match(full.code,/pub use crate::translated::original::C_LOW/);assert.match(result.support,/55296/);
  assert.throws(()=>build({'x.ts':value+' '},['x.ts'],{rust:[row]}),/stale public type registry/);
});
test('Windows compares original live reads, retained snapshots, missing versus undefined, and error identity to native public types',{
  skip:process.platform!=='win32',
},()=>{
  const result=build(support,['config.ts']),dir=mkdtempSync(join(tmpdir(),'public-type-parity-'));
  try{
    const js=ts.transpileModule(provider,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;
    const exports={};Function('exports',js)(exports);
    const old=exports.binder(Object.freeze({min:-0})),alias=old,first=old.current();
    alias.update(Object.freeze({min:3,text:undefined}));
    const failure={};let same;try{({current(){throw failure}}).current();}catch(e){same=e===failure;}
    const expected=[old===alias,old.current()===alias.current(),first===old.current(),Object.is(first.min,-0),
      Object.hasOwn(first,'text'),Object.hasOwn(old.current(),'text'),old.current().text===undefined,same];
    const src=join(dir,'src'),group=join(src,'public_types');mkdirSync(group,{recursive:true});
    writeFileSync(join(group,'mod.rs'),result.support+[...result.modules.keys()].map(p=>'pub mod '+wireModuleId(p)+';').join('\n'));
    for(const [p,m]of result.modules)writeFileSync(join(group,wireModuleId(p)+'.rs'),m.code);
    const runtime=fileURLToPath(new URL('../runtime',import.meta.url)).replaceAll('\\','/');
    writeFileSync(join(dir,'Cargo.toml'),'[package]\nname="public_type_parity"\nversion="0.0.1"\nedition="2021"\n[dependencies]\nported-runtime={path='+JSON.stringify(runtime)+'}\nserde_json="1"\n');
    writeFileSync(join(src,'main.rs'),[
      'pub use ported_runtime::wire;mod public_types;use public_types::*;use public_types::'+wireModuleId('config.ts')+'::*; use std::{rc::Rc,cell::RefCell};',
      'fn main(){let state=Rc::new(RefCell::new(Snapshot::freeze(F_Limits::new(-0.0,MaybeMissing::Missing))));',
      'let capture=state.clone();let reader=Reader::<M_current,_>::bind(move ||Ok(capture.borrow().clone()));let alias=reader.clone();',
      'let old=reader.m_current().ok().unwrap();*state.borrow_mut()=Snapshot::freeze(F_Limits::new(3.0,MaybeMissing::Present(MaybeUndefined::Undefined)));',
      'let now=reader.m_current().ok().unwrap();let failure:Thrown=Rc::new(10u32);let saved=failure.clone();',
      'let throwing=Reader::<M_current,bool>::bind(move||Err(saved.clone()));let thrown=throwing.m_current().err().unwrap();',
      'let results=[reader.same_reference(&alias),now.same_snapshot(&alias.m_current().ok().unwrap()),old.same_snapshot(&now),old.as_value().f_min().is_sign_negative(),',
      'matches!(old.as_value().f_text(),MaybeMissing::Present(_)),matches!(now.as_value().f_text(),MaybeMissing::Present(_)),',
      'matches!(now.as_value().f_text(),MaybeMissing::Present(MaybeUndefined::Undefined)),Rc::ptr_eq(&failure,&thrown)];println!("{}",serde_json::json!(results));}',
    ].join('\n'));
    const run=spawnSync('cargo',['run','--quiet','--offline'],{cwd:dir,encoding:'utf8',timeout:200000});
    assert.equal(run.status,0,run.error?.message??run.stderr);assert.deepEqual(JSON.parse(run.stdout),expected);
  }finally{rmSync(dir,{recursive:true,force:true});}
});

const forwarding={
  'source.ts':'interface Row {id:string}; export type {Row as SourceRow}; export type Count=number;',
  'barrel.ts':'export type {SourceRow as Entry, Count} from "./source.ts";',
  'left.ts':'export type * from "./barrel.ts";',
  'right.ts':'export type * from "./barrel.ts";',
  'entry.ts':'export type * from "./left.ts";export type * from "./right.ts";',
};
test('type-only stars, diamond aliases and namespace consumers keep the original type and proof paths',()=>{
  const rows={...forwarding,'consumer.ts':'import type * as model from "./entry.ts";export interface Use {row:model.Entry; count:model.Count}'};
  const r=build(rows,['entry.ts','consumer.ts']),entry=r.modules.get('entry.ts'),use=r.modules.get('consumer.ts');
  assert.equal(entry.whole,true);assert.equal(use.whole,true);
  assert.deepEqual(entry.types.map(t=>[t.name,t.origin,t.original]),[['Entry','source.ts','Row'],['Count','source.ts','Count']]);
  assert.deepEqual(entry.dependencies,['barrel.ts','left.ts','right.ts','source.ts']);
  assert.deepEqual(use.dependencies,['barrel.ts','entry.ts','left.ts','right.ts','source.ts']);
  assert.match(entry.code,/pub use crate::public_types::\w+::T_Row as T_Entry/);
  assert.equal(use.types[0].fields[0].rust,entry.types[0].rust);
  const clash={...rows,'right.ts':'export interface Entry {id:number}'};
  assert.equal(build(clash,['entry.ts']).coverage.whole,0);
  clash['entry.ts']+='export type {Entry} from "./left.ts";';
  assert.equal(build(clash,['entry.ts']).coverage.whole,1);
  for(const text of ['import "./effect.ts";','export {type SourceRow} from "./source.ts";',
    'export type {Unavailable} from "./source.ts";','export type * as all from "./source.ts";']){
    assert.equal(build({...rows,'entry.ts':text+rows['entry.ts']},['entry.ts']).coverage.whole,0);
  }
  assert.equal(build({'x.ts':'type Name=number;interface Other{a:boolean};export type {Other as Name};export interface Picked{n:Name}'}).coverage.whole,0);
  for(const source of ['export function f(){return 1}','export interface f{x:string};export const f=1;']){
    assert.equal(build({'source.ts':source,'use.ts':'export type {f} from "./source.ts";'},['use.ts']).coverage.whole,0);
  }
});
const genericTypes='export interface Box<T extends string,W=T> {readonly selected:T; next?:W|undefined}; export type Wrapper<P extends string>=Box<P>;';
test('specialized records bind lexical parameters, defaults and structural domains across module aliases',()=>{
  const rows={'types.ts':genericTypes,'mirror.ts':'export type { Wrapper as Alias } from "./types.ts";',
    'a.ts':'import type {Wrapper} from "./types.ts"; type Choice="a"|"b";export type A=Wrapper<Choice>;',
    'b.ts':'import type {Alias} from "./mirror.ts"; export type B=Alias<"b"|"a">;'};
  const r=build(rows,['a.ts','b.ts']),provider=r.modules.get('types.ts');
  assert.equal(r.coverage.whole,2);assert.equal(provider.whole,false);
  assert.deepEqual(provider.types.map(t=>t.instanceOf).sort(),['Box','Wrapper']);
  const id=m=>m.code.match(/pub type T_[AB] = ([^;]+);/)[1];
  assert.equal(id(r.modules.get('a.ts')),id(r.modules.get('b.ts')));
  assert.equal((r.support.match(/pub enum S_[0-9a-f]+/g)??[]).length,1);
  const fields=provider.types.find(t=>t.instanceOf==='Box').fields;
  assert.equal(fields[0].readonly,true);assert.equal(fields[1].optional,true);assert.match(fields[1].rust,/MaybeMissing<super::MaybeUndefined</);
  for(const text of ['Wrapper<number>','Box<string,number,boolean>','Box<Unknown>']){
    assert.equal(build({'types.ts':genericTypes,'u.ts':'import type {Box,Wrapper} from "./types.ts";export type A='+text+';'},['u.ts']).coverage.whole,0);
  }
  for(const decl of ['interface Bad<T=W,W=string>{a:T}','interface Bad<T=Bad>{a:T}']){
    assert.equal(build({'u.ts':decl+';export type R=Bad;'}).coverage.whole,0);
  }
  const shadowed=build({'root.ts':'type T=number; interface Parent {x:T};interface Child<T> extends Parent {y:T};export type R=Child<string>;'});
  const child=shadowed.modules.get('root.ts').types.find(t=>t.instanceOf==='Child');
  assert.equal(child.fields[0].rust,shadowed.modules.get('root.ts').types.find(t=>t.name==='T').rust);
  assert.equal(child.fields[1].rust,'crate::wire::WireText');
});
const mapped={
  'models.ts':'export interface Model { value:number; flag?:boolean|undefined; readonly id:string; }',
  'views.ts':'import type {Model} from "./models.ts"; export type View=Omit<Model,"flag">;export type Read=Readonly<Model>;export type One=Pick<Model,"flag">;',
};
test('record utilities preserve source handles and mutability; union branches must be disjoint using required tags',()=>{
  const arms='export type Result = {op:"get";available:true; info:{readonly n:number}}|{op:"get";available:false}|{op:"list";items:string[]};';
  const r=build({...mapped,'arms.ts':arms},['views.ts','arms.ts']),views=r.modules.get('views.ts'),u=r.modules.get('arms.ts');
  assert.equal(r.coverage.whole,2);
  assert.deepEqual(views.types.find(t=>t.name==='View').fields.map(t=>t.name),['value','id']);
  assert.equal(views.types.find(t=>t.name==='Read').fields.every(t=>t.readonly),true);
  assert.match(views.code,/pub fn from_source\(v:\&crate::public_types::\w+::T_Model/);
  assert.deepEqual(views.types.find(t=>t.name==='One').fields.map(f=>[f.name,f.optional]),[['flag',true]]);
  assert.ok(u.types[0].proofs.includes('discriminated-object-union'));assert.match(u.code,/pub enum U_Result_0 \{ V0\([^}]+V2\(/);
  assert.match(u.code,/LiteralBool<true>/);assert.match(u.code,/LiteralBool<false>/);
  for(const changed of [arms.replace('available:false','available:true'),arms.replace('available:false','available?:false'),arms.replace('op:"list"','op:string')]){
    assert.equal(build({'arms.ts':changed}).coverage.whole,0);
  }
  for(const t of ['Pick<Model,"unknown">','Pick<Model,never>','Readonly<Model,Model>']){
    assert.equal(build({...mapped,'bad.ts':'import type {Model} from "./models.ts";export type Bad='+t+';'},['bad.ts']).coverage.whole,0);
  }
  const shadow='type Omit<X,K>=never;type Model={id:string;value:number};export type Project=Omit<Model,"id">;';
  const shadowed=build({'x.ts':shadow}).modules.get('x.ts');
  assert.equal(shadowed.whole,true);assert.match(shadowed.code,/std::convert::Infallible/);
  assert.ok(!shadowed.types.some(t=>t.proofs.includes('mapped-record-view')));
});
test('Windows compares mapped record identity, subsequent writes, imported generic aliases and optional fields to TypeScript',{
  skip:process.platform!=='win32',
},()=>{
  const rows={...mapped,'template.ts':genericTypes,'first.ts':'import type {Wrapper} from "./template.ts";export type First=Wrapper<"a"|"b">;',
    'again.ts':'import type {Box} from "./template.ts";export type Again=Box<"b"|"a">;',
    'barrel.ts':'export type {View as PublicView,Read,One} from "./views.ts";'};
  const result=build(rows,['first.ts','again.ts','barrel.ts']),dir=mkdtempSync(join(tmpdir(),'public-view-parity-'));
  try{
    const original=[
      'import type {Model} from "./models.ts";import type {PublicView,Read,One} from "./barrel.ts";',
      'import type {First} from "./first.ts";import type {Again} from "./again.ts";',
      'export function observe(){const model:Model={value:-0,id:"id"};const v:PublicView=model, other:PublicView=model;',
      'const readonly:Read=model, opt:One=model;const before=Object.is(readonly.value,-0);v.value=4;',
      'const missing=Object.hasOwn(opt,"flag");model.flag=undefined;const first:First={selected:"b"};const again:Again=first;',
      'return [v===other,before,readonly.value,missing,Object.hasOwn(opt,"flag"),opt.flag===undefined,again===first,again.selected,Object.hasOwn(again,"next")];}',
    ].join('\n');
    const js=ts.transpileModule(original,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;
    const ex={};Function('exports',js)(ex);const expected=ex.observe();
    const src=join(dir,'src'),group=join(src,'public_types');mkdirSync(group,{recursive:true});
    writeFileSync(join(group,'mod.rs'),result.support+[...result.modules.keys()].map(p=>'pub mod '+wireModuleId(p)+';').join('\n'));
    for(const [p,m]of result.modules)writeFileSync(join(group,wireModuleId(p)+'.rs'),m.code);
    const runtime=fileURLToPath(new URL('../runtime',import.meta.url)).replaceAll('\\','/');
    writeFileSync(join(dir,'Cargo.toml'),'[package]\nname="public_view_parity"\nversion="0.0.1"\nedition="2021"\n[dependencies]\nported-runtime={path='+JSON.stringify(runtime)+'}\nserde_json="1"\n');
    writeFileSync(join(src,'main.rs'),[
      'pub use ported_runtime::wire;mod public_types; use public_types::{MaybeMissing,MaybeUndefined};',
      ...['barrel.ts','models.ts','first.ts','again.ts'].map(p=>'use public_types::'+wireModuleId(p)+'::*;'),
      'fn main(){let m=T_Model::new(-0.0,MaybeMissing::Missing,wire::WireText(vec![105,100]));',
      'let v=T_PublicView::from_source(&m);let other=T_PublicView::from_source(&m);let ro=T_Read::from_source(&m);let opt=T_One::from_source(&m);',
      'let before=ro.f_value().is_sign_negative();v.set_f_value(4.0);let present=matches!(opt.f_flag(),MaybeMissing::Present(_));',
      'm.set_f_flag(MaybeMissing::Present(MaybeUndefined::Undefined));',
      'let first=T_First::new(DefaultTag::from_units(&[98]).unwrap(),MaybeMissing::Missing);let again:T_Again=first.clone();',
      'println!("{}",serde_json::json!([v.same_object(&other),before,ro.f_value(),present,matches!(opt.f_flag(),MaybeMissing::Present(_)),',
      'matches!(opt.f_flag(),MaybeMissing::Present(MaybeUndefined::Undefined)),first.same_object(&again),String::from_utf16(again.f_selected().units()).unwrap(),matches!(again.f_next(),MaybeMissing::Present(_))]));}',
      'type DefaultTag='+result.modules.get('template.ts').types.find(t=>t.instanceOf==='Box').fields[0].rust+';',
    ].join('\n'));
    const run=spawnSync('cargo',['run','--quiet','--offline'],{cwd:dir,encoding:'utf8',timeout:200000});
    assert.equal(run.status,0,run.error?.message??run.stderr);assert.deepEqual(JSON.parse(run.stdout),expected);
  }finally{rmSync(dir,{recursive:true,force:true});}
});
