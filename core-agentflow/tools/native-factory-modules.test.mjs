import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {dirname,join} from 'node:path';
import test from 'node:test';
import {fileURLToPath} from 'node:url';
import ts from 'typescript';
import {nativeFactoryModules,nativeFactorySourcePaths,verifyNativeFactoryModules} from './native-factory-modules.mjs';

const provider=`export function make<T>(m:string,s:string):T {
  return (function blocked(){throw reason(m,s)}) as T;
}
const CODE='unsupported';
export function reason(a:string,b:string){const txt=\`fixture: \${b} on \${a}\`;console.error(txt);return Object.assign(new Error(txt), {code:CODE});}`;
const client=`import {make as build,reason} from './origin.ts';
const id='sample';
export const api=Object.assign(build(id,'a'),{open:build(id,'a.open')});
export function direct(){throw reason(id,'direct')}
export default {api,direct};`;
const registrar=`import * as one from './impl.ts';
import {members} from './list.ts';
const native={foo:()=>one};
const external={pkg:()=>one};
const declared=[...members].sort().join(',');
const wired=Object.keys(external).sort().join(',');
if(declared!==wired)throw new Error('different');
export function registry(){const table={...external};for(const [key,f] of Object.entries(native)){table[key]=f;table[\`test:\${key}\`]=f}return table;}`;
const files={'origin.ts':provider,'impl.ts':client,'table.ts':registrar,'list.ts':"export const members=['pkg'];",
  'worker.ts':"import {registry as build} from './table.ts';import {host} from './host.ts';if(enabled) host({staticModules:build()});"};
function fixture(overrides={}) {
  const sources=new Map(Object.entries({...files,...overrides}).map(([p,s])=>[p,Buffer.from(s)]));
  const result=nativeFactoryModules(sources,new Set(sources.keys()));
  const inputs=nativeFactorySourcePaths(result.modules,result.tables).map(path=>{
    const b=sources.get(path);
    return {path,gitBlob:createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex')};
  });
  return {...result,sources,replay:(outputs=result.files)=>verifyNativeFactoryModules(result.modules,result.tables,inputs,r=>sources.get(r.path),p=>outputs.get(p))};
}
test('factory caller resolves the lexical producer, creates the shared static method and closes all exports',()=>{
  const f=fixture();
  assert.deepEqual(f.modules.map(r=>r.path),['impl.ts','origin.ts']);
  assert.equal(f.modules[0].whole,true);
  assert.deepEqual(f.modules[0].exports.map(s=>s.name),['api','direct','default']);
  assert.deepEqual(f.tables[0].entries.map(r=>r.specifier),['pkg','foo','test:foo']);
  assert.equal(f.tables[0].uses[0].field,'staticModules');
  assert.deepEqual(f.replay(),{modules:2,publicValues:5,tables:1,routes:3,uses:1});
  const bad=new Map(f.files);bad.set(f.modules[0].target,'');
  assert.throws(()=>f.replay(bad),/Rust mismatch/);
});
test('shadowing, changing the logger order or an unresolved sibling import leave the module pending',()=>{
  assert.equal(fixture({'origin.ts':provider.replace('function blocked()','function reason()')}).modules.length,0);
  assert.equal(fixture({'origin.ts':provider.replace('console.error(txt);','void txt;')}).modules.length,0);
  assert.deepEqual(fixture({'impl.ts':"import './unchecked.ts';"+client}).modules.map(r=>r.path),['origin.ts']);
  assert.deepEqual(fixture({'impl.ts':client+'touchHost();'}).modules.map(r=>r.path),['origin.ts']);
});
test('changed source table agreement, alias assignment or shadowed caller earns no matching route proof',()=>{
  assert.equal(fixture({'list.ts':"export const members=['other'];"}).tables.length,0);
  assert.equal(fixture({'table.ts':registrar.replace('table[key]=f','table[key]=one')}).tables.length,0);
  assert.equal(fixture({'worker.ts':"import {registry as build} from './table.ts';import {host} from './host.ts';export function f(build){host({staticModules:build()})}"}).tables[0].uses.length,0);
});

const contents=p=>readFileSync(new URL('../'+p,import.meta.url));
const rustProbe=`use ported_runtime::factory_bindings::{CallError, Realm, Value};
use ported_runtime::wire::WireText;
use serde_json::{json, Value as Json};
use std::{rc::Rc,cell::RefCell,io::{self,Read}};
fn units(s: &str)->Vec<u16>{ s.encode_utf16().collect() }
fn property(v:&Value,k:&str)->Json {
    match v.get(&units(k)) {Some(Value::Text(t))=>json!(t.0),_=>Json::Null}
}
fn describe(v:&Value, ns:&ported_runtime::factory_bindings::Namespace, logs:&RefCell<Vec<Vec<u16>>>) -> Json {
    match v {
        Value::Bool(b)=>json!(b), Value::Number(n)=>json!(n), Value::Null=>Json::Null,
        Value::Text(s)=>json!(["text",s.0]), Value::Undefined=>json!(["undefined"]),
        Value::Object(_)=>json!(["record",v.own_enumerable_keys().iter().map(|k|{
            let child=v.get(k).unwrap();let alias=ns.iter().find(|(_,x)|x.same_reference(&child)).map(|(k,_)|*k);
            json!([k,alias,describe(&child,ns,logs)])
        }).collect::<Vec<_>>()]),
        Value::Function(f)=>{
            let fail=|ctor| {
                logs.borrow_mut().clear();
                let args=[Value::Null,Value::Text(WireText::from("ignored"))];
                let Err(CallError::Thrown(e))=(if ctor {f.construct(&args)}else{f.call(&args)}) else {panic!("original refusal missing")};
                (json!([property(&e,"name"),property(&e,"message"),property(&e,"code"),logs.borrow().clone()]),e)
            };
            let (called,a)=fail(false);let (created,b)=fail(true);
            let prototype=v.get(&units("prototype")).unwrap();
            let back=prototype.get(&units("constructor")).unwrap().same_reference(v);
            let fields=v.own_enumerable_keys().iter().map(|k|json!([k,describe(&v.get(k).unwrap(),ns,logs)])).collect::<Vec<_>>();
            json!(["function",f.name,f.length,called,created,a.same_reference(&b),back,fields])
        }
        _=>panic!("unexpected fixture value")
    }
}
fn main(){
    let mut input=String::new();io::stdin().read_to_string(&mut input).unwrap();
    let cases:Vec<(String,String,String)>=serde_json::from_str(&input).unwrap();
    let log=Rc::new(RefCell::new(vec![]));let sink=log.clone();
    let mut realm=Realm::new(move|s|{sink.borrow_mut().push(s.0.clone());Ok(())});
    let mut answers=vec![];
    for (owner,spec,path) in cases{
        log.borrow_mut().clear();
        if owner=="<provider>" {
            let (make,reason)=spec.split_once('|').unwrap();
            let ns=realm.load(&path).unwrap();
            let Value::Function(factory)=&ns[make] else {panic!("factory binding")};
            let Value::Function(builder)=&ns[reason] else {panic!("error binding")};
            let args=[Value::Text(WireText(vec![0xd800])),Value::Text(WireText(vec![0,0xdfff]))];
            let a=factory.call(&args).unwrap();let b=factory.construct(&args).unwrap();
            assert!(log.borrow().is_empty());
            let e=builder.construct(&args).unwrap();
            let error_log=log.borrow().clone();
            let mut alternate=Realm::new(|_|Err(CallError::Thrown(Value::Bool(false))));
            let alternate_ns=alternate.load(&path).unwrap();
            let Value::Function(other)=&alternate_ns[reason] else {panic!("error binding")};
            assert!(matches!(other.call(&args),Err(CallError::Thrown(Value::Bool(false)))));
            answers.push(vec![json!([a.same_reference(&b),property(&e,"message"),property(&e,"code"),error_log,describe(&a,&ns,&log)])]);
            continue;
        }
        let ns=realm.load_registered(&owner,&spec).unwrap();
        assert!(log.borrow().is_empty());assert!(Rc::ptr_eq(&ns,&realm.load(&path).unwrap()));
        answers.push(ns.iter().map(|(k,v)|json!([k,describe(v,&ns,&log)])).collect::<Vec<_>>());
    }
    println!("{}",serde_json::to_string(&answers).unwrap());
}`;

const nodeProbe=`import {readFileSync} from 'node:fs';import {pathToFileURL} from 'node:url';import {resolve} from 'node:path';
const cases=JSON.parse(readFileSync(0,'utf8')), logs=[];
const units=s=>Array.from({length:s.length},(_,i)=>s.charCodeAt(i));
console.error=s=>logs.push(units(s));
function view(value,ns){
  if(value===undefined)return ['undefined'];
  if(typeof value==='string')return ['text',units(value)];
  if(value===null||typeof value==='boolean'||typeof value==='number')return value;
  if(typeof value==='function'){
    const fail=ctor=>{logs.length=0;try{if(ctor)Reflect.construct(value,[null,'ignored']);else value(null,'ignored');}catch(e){return [[units(e.name),units(e.message),units(e.code),logs.slice()],e]}throw Error('missing refusal')};
    const [called,a]=fail(false),[created,b]=fail(true);
    return ['function',value.name,value.length,called,created,a===b,value.prototype.constructor===value,Object.keys(value).map(k=>[units(k),view(value[k],ns)])];
  }
  return ['record',Object.entries(value).map(([k,v])=>[units(k),Object.keys(ns).find(n=>ns[n]===v&&(typeof v==='object'&&v!==null||typeof v==='function'))??null,view(v,ns)])];
}
const out=[];for(const [owner,spec,path]of cases){logs.length=0;const ns=await import(pathToFileURL(resolve('original',path+'.mjs')));if(logs.length)throw Error('effect during initialization');
    if(owner==='<provider>'){
      const [make,reason]=spec.split('|'),args=[String.fromCharCode(0xd800),String.fromCharCode(0,0xdfff)];
      const a=ns[make](...args),b=Reflect.construct(ns[make],args);if(logs.length)throw Error('effect during closure construction');
      const e=Reflect.construct(ns[reason],args),seen=logs.slice(),sink=console.error,sentinel={};
      try{console.error=()=>{throw sentinel};ns[reason](...args);throw Error('throwing console did not propagate')}catch(err){if(err!==sentinel)throw err}finally{console.error=sink}
      out.push([[a===b,units(e.message),units(e.code),seen,view(a,ns)]]);continue;
    }
    out.push(Object.keys(ns).map(n=>[n,view(ns[n],ns)]));}
console.log(JSON.stringify(out));`;

test('Windows compares each original worker factory lookup, returned references, call and construction with Rust', {
  skip:process.platform!=='win32', timeout:600000,
},()=>{
  const t=JSON.parse(contents('upstream/translated.json'));
  const evidence=verifyNativeFactoryModules(t.factoryModules,t.factoryTables,t.factorySources,r=>contents(r.source),contents);
  assert.ok(evidence.uses&&evidence.routes);
  const dir=mkdtempSync(join(tmpdir(),'worker-factory-parity-'));
  const runtime=fileURLToPath(new URL('../runtime/',import.meta.url));
  try {
    const cases=t.factoryTables.flatMap(r=>r.entries.map(e=>[r.path,e.specifier,e.path]));
    for(const row of t.factoryModules){
      if(row.kind==='factory-provider'){
        const make=row.bindings.find(b=>b.kind==='factory').name, reason=row.bindings.find(b=>b.kind==='error').name;
        cases.push(['<provider>',make+'|'+reason,row.path]);
      }
      const f=join(dir,'original',row.path+'.mjs');
      mkdirSync(dirname(f),{recursive:true});
      const source=contents(row.source).toString();
      const own=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText;
      const tree=ts.createSourceFile(row.path,own,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
      let text=own;
      for(const s of [...tree.statements].reverse().filter(ts.isImportDeclaration)){
        const spec=s.moduleSpecifier.text;assert.ok(spec.startsWith('.')&&spec.endsWith('.ts'));
        text=text.slice(0,s.moduleSpecifier.getStart(tree))+JSON.stringify(spec+'.mjs')+text.slice(s.moduleSpecifier.end);
      }
      writeFileSync(f,text);
    }
    writeFileSync(join(dir,'originals.mjs'),nodeProbe);
    const runOptions={cwd:dir,input:JSON.stringify(cases),encoding:'utf8',maxBuffer:32*1024*1024,timeout:550000};
    const expected=spawnSync(process.execPath,['originals.mjs'],runOptions);
    assert.equal(expected.status,0,expected.error?.message??expected.stderr);
    mkdirSync(join(dir,'src'));
    writeFileSync(join(dir,'src/main.rs'),rustProbe);
    writeFileSync(join(dir,'Cargo.toml'),'[package]\nname="worker-factory-parity"\nversion="0.0.0"\nedition="2021"\n[dependencies]\nserde_json="1"\nported-runtime={path='+JSON.stringify(runtime.replaceAll('\\','/'))+'}\n');
    const got=spawnSync('cargo',['run','--offline','--quiet'],{...runOptions,env:{...process.env,CARGO_TARGET_DIR:process.env.CARGO_TARGET_DIR??join(runtime,'target')}});
    assert.equal(got.status,0,got.error?.message??got.stderr);
    assert.deepEqual(JSON.parse(got.stdout),JSON.parse(expected.stdout));
  } finally {rmSync(dir,{recursive:true,force:true});}
});
