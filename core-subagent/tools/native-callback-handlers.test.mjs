import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {fileURLToPath} from 'node:url';
import {runInNewContext} from 'node:vm';
import ts from 'typescript';
import {preloadChecker} from './electron-forwarding-shape.mjs';
import {callbackHandler} from './native-callback-handlers.mjs';
import {blob} from './native-host-types.mjs';

const original="export function handle<T>(read:()=>T):T{try{return read()}catch(error){throw new Fault(`prefix${(error as Error).message}end`,'CODE',{cause:error})}}";
function lower(src){
  const file=ts.createSourceFile('fixture.ts',src,ts.ScriptTarget.Latest,true),checker=preloadChecker(new Map([['fixture.ts',file]]));
  return callbackHandler({node:file.statements[0],name:'handle',exported:true},file,checker,n=>n.text==='Fault'&&{kind:'constructor',call:'crate::fixture::Fault',
    signature:{args:[{kind:'string'},{kind:'string',choices:['CODE']},{kind:'options',optional:true}]}});
}
test('synchronous generic callback result, exception access order and constructor shape',()=>{
  const row=lower(original);assert.ok(row.full);assert.equal(row.prefix,'prefix');assert.equal(row.suffix,'end');assert.equal(row.code,'CODE');
  assert.match(row.rust,/match read\(\)/);assert.match(row.rust,/error\.template_message\(\)\?/);
  for(const bad of [original.replace('return read()','return read(), read()'),original.replace('.message','.code'),
    original.replace('{cause:error}','{cause:read}'),original.replace("'CODE'","'UNLISTED'"),
    original.replace('throw new','return new'),original.replace('catch(error)','catch(other)'),original.replace('read:()=>T','read:(v:string)=>T')])
    assert.equal(lower(bad),undefined);
});

function commonJS(bytes,path,require){
  const js=ts.transpileModule(bytes.toString(),{fileName:path,compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.CommonJS}}).outputText;
  const exports={};runInNewContext(js,{exports,require},{timeout:2000});return exports;
}
const scenarios=['success','plain','missing','getter','coercion','getter-throws','coercion-throws'];
export function callbackCases(manifest,read){
  const byPath=new Map(manifest.importSources.map(r=>[r.path,r])),cache=new Map();
  function load(path,allowed){
    if(cache.has(path))return cache.get(path);
    const input=byPath.get(path);assert.ok(input);const raw=read(input.source);assert.equal(blob(raw),input.gitBlob);
    const exports=commonJS(raw,path,spec=>{const dep=allowed.find(e=>e.specifier===spec);assert.ok(dep);return load(dep.target,[]);});
    cache.set(path,exports);return exports;
  }
  const results=[];
  for(const r of manifest.importModules)for(const b of r.bodies.filter(b=>b.operation==='callback-error-template')){
    const source=load(r.path,r.initialization.requests);
    for(const mode of scenarios){
      const calls=[],success={},replacement={},failure=mode==='missing'?Object.create(null):{
        get message(){calls.push('get');if(mode==='getter-throws')throw replacement;
          if(mode==='coercion'||mode==='coercion-throws')return {[Symbol.toPrimitive](hint){calls.push(hint);if(mode==='coercion-throws')throw replacement;return '\ud801end';}};
          return mode==='getter'?'\ud800':'normal';}};
      let got;try{const value=source[b.name](()=>{calls.push('read');if(mode==='success')return success;throw failure;});
        got={returned:value===success};}catch(e){got=e===replacement?{rethrown:true}:{wrapped:e instanceof source[b.callee],cause:e.cause===failure,
          message:Array.from({length:e.message.length},(_,i)=>e.message.charCodeAt(i)),code:e.code};}
      results.push({id:r.module+'::'+b.name,mode,calls,got});
    }
  }
  return results;
}
export function callbackProbe(modules){
  const arms=[],classes=[];
  for(const r of modules)for(const b of r.bodies.filter(b=>b.operation==='callback-error-template')){
    assert.match(r.module,/^port_\w+$/);assert.match(b.name,/^\w+$/);
    assert.match(b.constructor,/^crate::error_classes::port_\w+::[A-Za-z_]\w*$/);
    classes.push(JSON.stringify(r.module+'::'+b.name)+' => &'+b.constructor.replace(/^crate::/,'ported_runtime::').replace(/::(\w+)$/,'::C_$1'));
    arms.push(JSON.stringify(r.module+'::'+b.name)+' => ported_runtime::import_modules::'+r.module+'::f_'+b.name+'(read)');
  }
  return `use ported_runtime::{native_callback_exception::CallbackException as Thrown,wire::WireText,error_classes::{NativeCause,NativeError}};
use serde_json::{json,Value};use std::{cell::RefCell,io::{self,Read},rc::Rc};
fn main(){let mut input=String::new();io::stdin().read_to_string(&mut input).unwrap();for row in serde_json::from_str::<Vec<Value>>(&input).unwrap(){
let log=Rc::new(RefCell::new(Vec::<&str>::new()));let events=log.clone();let mode=row["mode"].as_str().unwrap().to_owned();
let success=Rc::new(());let original=NativeCause::new(1_u8);let replacement=NativeCause::new(2_u8);let saved=replacement.clone();let src=original.clone();let out=success.clone();
let read=move || {events.borrow_mut().push("read");if mode=="success"{return Ok(out);}Err(Thrown::new(src,move |_|{
if mode!="missing"{events.borrow_mut().push("get");}if mode.starts_with("coercion"){events.borrow_mut().push("string");}
if mode.ends_with("-throws"){return Err(Thrown::new(saved.clone(), |_|unreachable!()));}
Ok(match mode.as_str(){"missing"=>WireText::from("undefined"),"coercion"=>WireText(vec![0xd801,101,110,100]),"getter"=>WireText(vec![0xd800]),_=>WireText::from("normal")})}))};
let class=match row["id"].as_str().unwrap(){${classes.join(',')},_=>panic!("unknown callback")};
let result=match row["id"].as_str().unwrap(){${arms.join(',')},_=>panic!("unknown callback")};
let got=match result{Ok(v)=>json!({"returned":Rc::ptr_eq(&v,&success)}),Err(e) if e.cause().identical(&replacement)=>json!({"rethrown":true}),
Err(e)=>{let err=e.cause().downcast_ref::<NativeError>().unwrap();let code=String::from_utf16(&err.fields["code"].as_ref().unwrap().0).unwrap();
json!({"wrapped":err.instance_of(class),"cause":err.cause.as_ref().unwrap().identical(&original),"message":err.message.0,"code":code})}};
assert_eq!(got,row["got"]);assert_eq!(json!(*log.borrow()),row["calls"]);}}
`;
}
test('Windows compares generated catch handling with each original callback and error constructor',{skip:process.platform!=='win32',timeout:600000},()=>{
  const root=fileURLToPath(new URL('../',import.meta.url)),read=p=>readFileSync(join(root,p)),m=JSON.parse(read('upstream/translated.json'));
  const cases=callbackCases(m,read);assert.ok(cases.length>=scenarios.length);
  const dir=mkdtempSync(join(tmpdir(),'native-callback-'));try{
    mkdirSync(join(dir,'src'));writeFileSync(join(dir,'src/main.rs'),callbackProbe(m.importModules));
    writeFileSync(join(dir,'Cargo.toml'),'[package]\nname="native-callback-comparison"\nversion="0.0.0"\nedition="2021"\n[dependencies]\nserde_json="1"\nported-runtime={path='+JSON.stringify(join(root,'runtime').replaceAll('\\','/'))+'}\n');
    const run=spawnSync('cargo',['run','--offline','--quiet'],{cwd:dir,input:JSON.stringify(cases),encoding:'utf8',timeout:560000,
      env:{...process.env,CARGO_TARGET_DIR:process.env.CARGO_TARGET_DIR??join(root,'runtime','target')}});
    assert.equal(run.status,0,run.error?.message??run.stderr);
  }finally{rmSync(dir,{recursive:true,force:true});}
});
