import test from 'node:test';
import assert from 'node:assert/strict';
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {publicTypeCompositions} from './public-type-compositions.mjs';
import {projectionProbe} from './public-type-projections-parity.mjs';
const build=(files,candidates=Object.keys(files))=>publicTypeCompositions(new Map(Object.entries(files)),{},{candidates:new Set(candidates)});
test('mixed modules expose only independently closed named public types and proven aliases',()=>{
 const files={'types.ts':'interface Hidden{key:string};export interface Valid{v:Hidden};export interface Broken{v:Missing};start();',
   'entry.ts':'export {type Valid as Alias,type Broken as Bad} from "./types.ts";export type {Valid as Again} from "./types.ts";run();'};
 const out=build(files);assert.equal(out.coverage.whole,0);const m=out.modules.get('entry.ts');
 assert.deepEqual(m.types.map(t=>t.name).sort(),['Again','Alias']);assert.deepEqual(m.dependencies,['types.ts']);
 const t=out.modules.get('types.ts');assert.deepEqual(t.types.filter(t=>t.publicDeclaration).map(t=>t.name),['Valid']);assert.ok(t.types.some(t=>t.name==='Hidden'&&!t.publicDeclaration));
 assert.ok(!build({...files,'augment.ts':'export {};declare module "./types.ts"{interface Valid{extra:unknown}}'}).modules.has('entry.ts'));
 const partial=build({'a.ts':'export interface A{v:B}; export interface B{r:A;unknown:Missing};export interface Good{v:string};run()'}).modules.get('a.ts');
 assert.deepEqual(partial.types.map(t=>t.name),['Good']);
});
test('callable types preserve receiver, arity, optional undefined, typed rest, void result and lexical type identity',()=>{
 const input='export type U=(this:string,r:number,o?:unknown,u?:string|undefined,...rest:readonly boolean[])=>void;';
 const m=build({'c.ts':input}).modules.get('c.ts');assert.equal(m.whole,true);
 assert.match(m.code,/NativeCallable<crate::wire::WireText, \(f64,\), super::OptionalArgument<super::Unknown, super::OptionalArgument<super::MaybeUndefined<crate::wire::WireText>, Vec<bool>>>, super::IgnoredReturn>/);
 for(const t of ['<T>(x:T)=>T','(x:string)=>Promise<string>','(x?:string,y:number)=>string','new (x:string)=>string','(...args:[string, number])=>string','(x:Missing)=>string'])assert.equal(build({'c.ts':'export type C='+t+';'}).modules.size,0,t);
 assert.equal(build({'c.ts':'export type Wrap<T>=(p?:T)=>string;'}).coverage.whole,0);
 const shadow='type Array<T>=string;export type R=(...p:Array<string>)=>void';assert.equal(build({'c.ts':shadow}).modules.size,0);
});
test('recursive JSON projections verify both edges and preserve independent readonly permissions',()=>{
 const base='export type V=null|boolean|string|number|ARR|{MOD[k:string]:V};';
 for(const [arr,mod,name] of [['V[]','','MutableJson'],['readonly V[]','','ReadonlyArrayJson'],['V[]','readonly ','ReadonlyObjectJson'],['readonly V[]','readonly ','RecursiveValue']]){
   const m=build({'v.ts':base.replace('ARR',arr).replace('MOD',mod)}).modules.get('v.ts');assert.equal(m.whole,true);assert.match(m.code,new RegExp('pub type T_V = super::'+name+';'));
 }
 for(const x of [base.replace('ARR','V[]').replace('MOD','').replace('boolean|',''),base.replace('ARR','V[]').replace('MOD','').replace(':V}',':unknown}'),base.replace('ARR','Other[]').replace('MOD','')])assert.ok(!build({'v.ts':x}).modules.get('v.ts')?.types.some(t=>t.name==='V'&&t.proofs.includes('recursive-json-family')));
});
test('record intersections project named live bases, distribute a union and reject overlapping fields or ambiguous variants',()=>{
 const model='export interface Common{readonly id:string;count:number}';
 const body='import type {Common} from "./a.ts";export type V={readonly kind:"start";enabled:boolean}|({readonly kind:"continue"} & Common);export type W={readonly context:string}&({k:false}|{k:true;reason?:string});';
 const m=build({'a.ts':model,'b.ts':body}).modules.get('b.ts');assert.equal(m.whole,true);assert.match(m.code,/pub fn as_base\(&self\)/);assert.match(m.code,/self\.as_base\(\)\.set_f_count/);assert.match(m.code,/MaybeMissing<crate::wire::WireText>/);
 for(const bad of ['{readonly id:number} & Common','{a:string}&{a:number}','{a:string}&({k:"x"}|{k:"x"})','{a:string}&(unknown|string)']){
   const r=build({'a.ts':model,'b.ts':'import type {Common} from "./a.ts";export type V='+bad},['b.ts']);assert.equal(r.coverage.whole,0,bad);
 }
});
test('const singleton types use pinned declarations, literal annotations and UTF-16 tuple elements',()=>{
 const base='export const LIMIT=4 as const;export const MODES=["a","\\ud800","a"] as const;';
 const consumer='import type {LIMIT,MODES} from "./a.ts";export type Bound=typeof LIMIT;export type Mode=typeof MODES[number]';
 const out=build({'a.ts':base,'b.ts':consumer},['b.ts']);assert.equal(out.coverage.whole,1);assert.match(out.modules.get('b.ts').code,/LiteralNumber<0x4010000000000000>/);assert.match(out.support,/55296/);
 for(const src of [base.replace('LIMIT=','LIMIT:number='),base.replace('"] as const','"]'),base.replace('"a","\\ud800"','other,"\\ud800"')])assert.equal(build({'a.ts':src,'b.ts':consumer},['b.ts']).coverage.whole,0);
});
test('Windows compares native projected callbacks and recursive mutable data with the pinned declarations',{skip:process.platform!=='win32'},()=>{
 const manifest=JSON.parse(readFileSync(new URL('../upstream/translated.json',import.meta.url),'utf8'));
 const probe=projectionProbe(manifest),dir=mkdtempSync(join(tmpdir(),'native-projected-types-'));
 try{mkdirSync(join(dir,'src'));writeFileSync(join(dir,'src','main.rs'),probe.source);
  const runtime=fileURLToPath(new URL('../runtime',import.meta.url)).replaceAll('\\','/');
  writeFileSync(join(dir,'Cargo.toml'),'[package]\nname="projected_types_parity"\nversion="0.1.0"\nedition="2021"\n[dependencies]\nported-runtime={path='+JSON.stringify(runtime)+'}\nserde_json="1"\n');
  const r=spawnSync('cargo',['run','--quiet','--offline'],{cwd:dir,encoding:'utf8',timeout:300000});assert.equal(r.status,0,r.error?.message??r.stderr);assert.deepEqual(JSON.parse(r.stdout),probe.expected);
 }finally{rmSync(dir,{recursive:true,force:true});}
});
