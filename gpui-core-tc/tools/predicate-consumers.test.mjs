import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {spawnSync} from 'node:child_process';
import {mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import test from 'node:test';
import ts from 'typescript';
import {nativePredicates, predicateCandidates} from './native-predicates.mjs';
import {predicateConsumers} from './predicate-consumers.mjs';
import {wireModuleId} from './wire-catalog.mjs';

const source = {
  'seed.ts':`
    export function record(x:unknown):x is Record<string,unknown> {
      return typeof x==='object' && x!==null && !Array.isArray(x)
    }
    export function named(x:any){return x.name === 'ok'}
  `,
  'barrel.ts':"export {record as valid, named} from './seed.ts';",
  'callers.ts':`
    import {valid as shape, named} from './barrel.ts'; import * as ns from './seed.ts';
    export function selected(x:any){if(!Array.isArray(x))return []; return x.filter(named)}
    export function first(x:any){return Array.isArray(x) ? x.find(named) : undefined}
    export function any(x:any){return Array.isArray(x) && x.some(named)}
    export function wrapped(x:any){if(!shape(x))return;const value=x.data;return {value, tag:x.kind, z:-0}}
    export function all(x:any){return Array.isArray(x) && x.every(ns.record)}
    export function pair(x:any){return ns.record(x) && all(x.rows)}
    export function nested(x:any){return shape(x) && typeof x.kind==='string'}
    export function local(x:any){const shape=(s:any)=>true;return shape(x)}
    export function notGuarded(x:any){return x.filter(named)}
    export function promise(x:any){return Array.isArray(x) && x.every(async e=>named(e))}
  `,
  'effect.ts':"export {record} from './seed.ts'; activate();",
  'held.ts':"import {record} from './effect.ts'; export function held(x:any){return record(x)}",
  'missing-binding.ts':"import {absent} from './seed.ts';export {record} from './seed.ts';",
  'missing-caller.ts':"import {record} from './missing-binding.ts';export function missing(x:any){return record(x)}",
  'secret.ts':"function record(x:any){return typeof x==='object'}; export {};",
  'not-exported.ts':"import {record} from './secret.ts'; export function hidden(x:any){return record(x)}",
  'changed.ts':"function a(x:any){return x===null};a=(x:any)=>true;export const b=(x:any)=>a(x);",
};
const hash=bytes=>createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
function fixture(){
  const sources=new Map(Object.entries(source).map(([p,s])=>[p,Buffer.from(s)]));
  const seeds=nativePredicates(sources);
  const registry=(result)=>[...result.modules].map(([path,m])=>({path,module:wireModuleId(path),gitBlob:hash(sources.get(path)),functions:m.functions}));
  const seedRows=registry(seeds);
  const consumers=predicateConsumers(sources,seedRows);
  return {sources,seeds,consumers,seedRows,consumerRows:registry(consumers)};
}
test('stable scope, immutable ESM exports and the original array callback are required for Rust linkage',()=>{
  const {consumers,sources,seedRows}=fixture();
  const group=consumers.modules.get('callers.ts');
  assert.deepEqual(group.functions.map(f=>f.name).sort(),['all','any','first','nested','pair','selected','wrapped']);
  assert.deepEqual([...consumers.modules.keys()],['callers.ts']);
  assert.equal(consumers.coverage.heldImportEffects,2);
  assert.match(group.rust,/array_filter\(value, crate::native_predicates::\w+::f_named\)/);
  assert.match(group.rust,/Projection::Number\(-0\.0\)/);
  assert.equal(group.functions.find(r=>r.name==='pair').dependencies.find(d=>d.name==='all').kind,'consumer');
  const aliases=group.functions.find(r=>r.name==='all').dependencies[0].sites;
  assert.deepEqual(aliases.map(({binding,member})=>[binding,member]),[['ns','record']]);
  const occupied=new Map([['callers.ts',new Set(['selected'])]]);
  assert.equal(predicateConsumers(sources,seedRows,{occupied}).coverage.duplicates,1);
  assert.throws(()=>predicateConsumers(sources,seedRows.map(r=>({...r,gitBlob:'stale'}))),/Stale predicate owner/);
});

const units=v=>Array.from({length:v.length},(_,i)=>v.charCodeAt(i));
function canonical(v,owned) {
  if (v===undefined) return ['u'];
  if (v===null) return ['n'];
  if (typeof v==='boolean') return ['b',v];
  if (typeof v==='string') return ['s',units(v)];
  if (typeof v==='number') {
    const b=new DataView(new ArrayBuffer(8));b.setFloat64(0,v);
    return ['d',b.getBigUint64(0).toString(16).padStart(16,'0')];
  }
  if (Array.isArray(v)) return [owned.has(v)?'a':'new-a',v.map(x=>canonical(x,owned))];
  return [owned.has(v)?'o':'new-o',Object.entries(v).map(([k,x])=>[units(k),canonical(x,owned)])];
}
function inputVectors(all) {
  const fields=[...new Set(all.flatMap(f=>f.fields))], literals=[...new Set(all.flatMap(f=>f.literals))];
  const raw=[undefined,'null','true','false','0','-0','1.5','1e400','9007199254740991','9007199254740992',
    '""','"\\ud800"','[]','[null]','[{},null]','[null,{}]','{}','{"__proto__":true}'];
  const samples=[...literals,'ok','text',null,true,false,0,1,[],[{}],{name:'ok'}];
  for(const v of samples) {
    raw.push(JSON.stringify(v),JSON.stringify([v]),JSON.stringify([v,null]),JSON.stringify([null,v]));
    for(const k of fields) raw.push(JSON.stringify({[k]:v}),JSON.stringify([{[k]:v}]));
    const obj=Object.fromEntries(fields.map(k=>[k,v]));
    raw.push(JSON.stringify(obj),JSON.stringify([obj,obj]));
    for(const k of fields) for(const x of [undefined,true,1,'text',[{}],{}]) raw.push(JSON.stringify({...obj,[k]:x}));
  }
  return [...new Set(raw)];
}
function oracle(seedRows,consumerRows,read) {
  const catalog=new Map(), cache=new Map(), loaded=new Map();
  for(const row of [...seedRows,...consumerRows]) {
    if (!loaded.has(row.path)) {
      const raw=read(row);
      assert.equal(hash(raw),row.gitBlob,row.path);
      loaded.set(row.path,ts.createSourceFile(row.path,raw.toString(),ts.ScriptTarget.Latest,true));
    }
    for(const f of row.functions) catalog.set(row.path+'\0'+f.name,{row,f});
  }
  function obtain(path,name) {
    const key=path+'\0'+name;
    if(cache.has(key))return cache.get(key);
    const {row,f}=catalog.get(key), file=loaded.get(row.path);
    const {fn}=predicateCandidates(file).find(x=>x.name===name && x.fn.getStart(file)===f.start);
    const bindings=new Map(), all=[f];
    for(const d of f.dependencies??[]) {
      const dep=obtain(d.path,d.name);all.push(...dep.all);
      for(const site of d.sites) {
        if(site.member) {
          if(!bindings.has(site.binding))bindings.set(site.binding,Object.create(null));
          bindings.get(site.binding)[site.member]=dep.call;
        } else bindings.set(site.binding,dep.call);
      }
    }
    const body=fn.body.getText(file);
    const js=ts.transpileModule('function original('+f.param+') '+(ts.isBlock(fn.body)?body:'{return ('+body+');}'),
      {compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText;
    const call=new Function(...bindings.keys(),'"use strict";\n'+js+'\nreturn original;')(...bindings.values());
    const entry={call,all:[...new Set(all)]};cache.set(key,entry);return entry;
  }
  return obtain;
}
function matrix(seedRows,consumerRows,read,crate,arms,cases,expected,titles) {
  const get=oracle(seedRows,consumerRows,read);
  for(const row of consumerRows) for(const f of row.functions) {
    const {call,all}=get(row.path,f.name);
    const idx=arms.length, callee=crate+'::predicate_consumers::'+row.module+'::'+f.symbol+'(value)';
    const view=f.result==='predicate'?'|v|serde_json::json!(["b",v])':crate==='crate'?'local_view':'product_view';
    arms.push(idx+' => '+callee+'.map('+view+').map_err(|e|e.to_string()),');
    titles.push(row.path+'#'+f.name);
    for(const raw of inputVectors(all)) {
      const input=raw===undefined?undefined:JSON.parse(raw), owned=new WeakSet();
      function walk(v){if(v&&typeof v==='object'){owned.add(v);for(const child of Object.values(v))walk(child);}}
      walk(input);cases.push({idx,raw});
      try{expected.push(['ok',canonical(raw===undefined?call():call(input),owned)]);}
      catch(error){expected.push([error.name,error.message]);}
    }
  }
}

const rustView=`
fn borrowed(v: JsonRef<'_>) -> Value {
    use wire::JsonKind::*;
    match v.kind() {
        Null => json!(["n"]), Bool => json!(["b",v.boolean().unwrap()]),
        Text => json!(["s",v.text().unwrap().0]), Number => json!(["d",format!("{:016x}",v.number().unwrap().to_bits())]),
        Array => json!(["a",v.items().unwrap().map(borrowed).collect::<Vec<_>>()]),
        Object => json!(["o",v.keys().unwrap().into_iter().map(|k|json!([k.0,borrowed(v.field(&k.0).unwrap())])).collect::<Vec<_>>()]),
    }
}
macro_rules! view {
    ($name:ident,$ty:path) => {
        fn $name(value: $ty) -> Value {
            use $ty as P;
            match value {
                P::Borrowed(v) => borrowed(v), P::Undefined => json!(["u"]), P::Null => json!(["n"]),
                P::Text(t) => json!(["s",t]), P::Bool(b) => json!(["b",b]),
                P::Number(n) => json!(["d",format!("{:016x}",n.to_bits())]),
                P::Array(v) => json!(["new-a",v.into_iter().map($name).collect::<Vec<_>>()]),
                P::Object(v) => json!(["new-o",v.into_iter().map(|(k,x)|json!([k.encode_utf16().collect::<Vec<_>>(),$name(x)])).collect::<Vec<_>>()]),
            }
        }
    }
}
view!(product_view,ported_runtime::predicate_consumers::Projection);
view!(local_view,crate::predicate_consumers::Projection);
`;

test('Windows compares registered caller results, allocations, throws, binding aliases and callback short-circuiting', {
  skip:process.platform!=='win32',timeout:600000,
},()=>{
  const base=new URL('../',import.meta.url), runtime=fileURLToPath(new URL('runtime/',base));
  const read=row=>readFileSync(new URL(row.source,base));
  const r=JSON.parse(readFileSync(new URL('upstream/translated.json',base)));
  assert.ok(r.predicateConsumerModules.length);
  const arms=[],cases=[],expected=[],titles=[];
  matrix(r.predicateModules,r.predicateConsumerModules,read,'ported_runtime',arms,cases,expected,titles);
  const synthetic=fixture();
  matrix(synthetic.seedRows,synthetic.consumerRows,r=>synthetic.sources.get(r.path),'crate',arms,cases,expected,titles);
  const dir=mkdtempSync(join(tmpdir(),'predicate-consumer-cases-'));
  try {
    for(const [name,group]of [['native_predicates',synthetic.seeds],['predicate_consumers',synthetic.consumers]]){
      const dest=join(dir,'src',name);mkdirSync(dest,{recursive:true});const mods=[];
      for(const [p,m] of group.modules){const n=wireModuleId(p);mods.push('pub mod '+n+';');writeFileSync(join(dest,n+'.rs'),m.rust);}
      writeFileSync(join(dest,'mod.rs'),group.support+'\n'+mods.join('\n'));
    }
    writeFileSync(join(dir,'Cargo.toml'),'[package]\nname="predicate-consumer-cases"\nversion="0.0.0"\nedition="2021"\n'+
      '[dependencies]\nported-runtime={path='+JSON.stringify(runtime.replaceAll('\\','/'))+'}\nserde_json="1"\n');
    writeFileSync(join(dir,'src/main.rs'),`
pub use ported_runtime::{wire,wire_json};
mod native_predicates; mod predicate_consumers;
use wire_json::{WireJson,JsonRef};
use serde_json::{Value,json};
use std::io::{self,Read};
${rustView}
fn main() {
    let mut input=String::new(); io::stdin().read_to_string(&mut input).unwrap();
    let cases:Vec<Value>=serde_json::from_str(&input).unwrap();
    let out:Vec<_>=cases.iter().map(|case| {
        let doc=case["raw"].as_str().map(|s|serde_json::from_str::<WireJson>(s).unwrap());
        let value=doc.as_ref().map(WireJson::root);
        let result=match case["idx"].as_u64().unwrap() {
            ${arms.join('\n            ')}
            _=>unreachable!()
        };
        match result {Ok(v)=>json!(["ok",v]),Err(e)=>json!(["TypeError",e])}
    }).collect();
    println!("{}",serde_json::to_string(&out).unwrap());
}`);
    const run=spawnSync('cargo',['run','--offline','--quiet'],{cwd:dir,input:JSON.stringify(cases),encoding:'utf8',timeout:550000,
      maxBuffer:64*1024*1024,env:{...process.env,CARGO_TARGET_DIR:process.env.CARGO_TARGET_DIR??join(runtime,'target')}});
    assert.equal(run.status,0,run.error?.message??run.stderr);
    const out=JSON.parse(run.stdout);assert.equal(out.length,cases.length);
    for(let i=0;i<cases.length;i++)assert.deepEqual(out[i],expected[i],titles[cases[i].idx]+' '+(cases[i].raw??'<omitted>'));
  }finally{rmSync(dir,{recursive:true,force:true});}
});
