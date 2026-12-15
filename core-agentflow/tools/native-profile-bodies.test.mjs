import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {mkdtempSync,readFileSync,mkdirSync,writeFileSync,rmSync} from 'node:fs';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import test from 'node:test';
import {fileURLToPath} from 'node:url';
import {runInNewContext} from 'node:vm';
import ts from 'typescript';
import {blob} from './native-host-types.mjs';
import {preloadChecker} from './electron-forwarding-shape.mjs';
import {profileBody} from './native-profile-bodies.mjs';

const guard="function valid(x:unknown):x is Thing {if(x===null||(typeof x!=='object'&&typeof x!=='function'))return false;const m=Reflect.get(x,'metadata');return Reflect.get(x,Symbol.for('mark'))===true&&typeof Reflect.get(x,'kind')==='string'&&m!==null&&typeof m==='object'}";
const flat="function list(v:Row[]):Row[]{return v.flatMap(r=>[r,...r.collect&&Array.isArray(r.items)?list(r.items as Row[]):[]])}";
function project(raw){const f=ts.createSourceFile('fixture.ts',raw,99,true),c=preloadChecker(new Map([['fixture.ts',f]])),n=f.statements.find(ts.isFunctionDeclaration);
  return profileBody({name:n.name.text,node:n,exported:true},f,c,()=>({rust:'crate::foo::Thing',name:'Thing',origin:'types.ts'}));}
test('property guard retains registered symbol, eager read and actual returned predicate type',()=>{
  const r=project(guard);assert.equal(r.full,true);assert.deepEqual(r.reads,[['Text','metadata'],['RegisteredSymbol','mark'],['Text','kind']]);assert.match(r.rust,/Guarded::check/);
  for(const src of ["const Reflect={get(){return 1}};"+guard,guard.replace("Symbol.for('mark')","Symbol('mark')"),
    guard.replace("typeof x!=='function'","typeof x==='function'"),guard.replace('Reflect.get(x,','Reflect.get(m,')])assert.equal(project(src),undefined);
});
test('depth-first expansion checks row, receiver, recursive binding, test and reread key',()=>{
  const r=project(flat);assert.equal(r.full,false);assert.deepEqual([r.flag,r.children],['collect','items']);
  for(const src of [flat.replace('list(r.items','list(r.other'),flat.replace('[r,...','[v,...'),flat.replace('Array.isArray','Array.from'),
    'const Array={isArray(){return true}};'+flat,flat.replace('list(r.items','other(r.items')])assert.equal(project(src),undefined);
});

const casesForGuard=['undefined','null','number','symbol','function','object','absent','string-key','bad-type','null-meta','function-meta','throw-meta','throw-mark','throw-type'];
const casesForFlat=['empty','plain','shared','false-group','non-array'];
function loadFunction(row,fn,read){
  const bytes=read(row.source);assert.equal(blob(bytes),row.gitBlob);
  const file=ts.createSourceFile(row.path,bytes.toString(),99,true),d=file.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text===fn.name);
  assert.deepEqual([d.getStart(file),d.end],fn.range);
  const code=ts.transpileModule(d.getText(file).replace(/^export\s+/,''),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
  return runInNewContext(code+'\n'+d.name.text,Object.create(null),{timeout:2000});
}
export function profileCases(rows,read){
  const result=[];
  for(const row of rows)for(const body of row.bodies){
    if(!['recursive-flat-map','reflect-type-predicate'].includes(body.operation))continue;
    const original=loadFunction(row,body,read),id=row.module+'::'+body.name;
    if(body.operation==='recursive-flat-map'){for(const mode of casesForFlat){
      const leaf={id:0},group={id:1,[body.flag]:true,[body.children]:[leaf]},outer={id:2,[body.flag]:mode==='false-group'?0:{},[body.children]:mode==='non-array'?'no':[group,leaf]};
      const input=mode==='empty'?[]:mode==='plain'?[leaf]:[outer,group,leaf];const values=[leaf,group,outer],actual=original(input);
      result.push({id,mode,result:actual.map(o=>values.indexOf(o)),fresh:actual!==input&&original(input)!==actual});
    }continue;}
    const [[,meta],[,mark],[,type]]=body.reads;
    for(const mode of casesForGuard){
      const events=[],failure={},subject=mode==='function'?function(){}:{};
      function readKey(label,getter){events.push(label);if(mode==='throw-'+label)throw failure;return getter();}
      Object.defineProperty(subject,meta,{get:()=>readKey('meta',()=>mode==='null-meta'?null:mode==='function-meta'?function(){}:[])});
      if(mode==='string-key')subject[mark]=true;
      Object.defineProperty(subject,Symbol.for(mark),{get:()=>readKey('mark',()=>!['absent','string-key'].includes(mode))});
      Object.defineProperty(subject,type,{get:()=>readKey('type',()=>mode==='bad-type'?null:'kind')});
      const input=mode==='undefined'?undefined:mode==='null'?null:mode==='symbol'?Symbol('value'):mode==='number'?5:subject;
      let value;try{value=original(input);}catch(error){assert.equal(error,failure);value='thrown';}
      result.push({id,mode,events,value});
    }
  }
  return result;
}
export function profileProbe(rows,root){
  const modules=[],arms=[];
  for(const r of rows)for(const b of r.bodies){
    if(!['recursive-flat-map','reflect-type-predicate'].includes(b.operation))continue;
    assert.match(r.module,/^port_\w+$/);assert.match(b.name,/^[A-Za-z_]\w*$/);
    const id=JSON.stringify(r.module+'::'+b.name),target=b.exported?'ported_runtime::import_modules::'+r.module:r.module;
    if(!b.exported){assert.match(r.target,/^runtime\/src\/import_modules\/port_\w+\.rs$/);modules.push('#[path='+JSON.stringify(join(root,r.target).replaceAll('\\','/'))+'] mod '+r.module+';');}
    if(b.operation==='recursive-flat-map')arms.push(id+' => check_flat(row,'+target+'::f_'+b.name+','+JSON.stringify(b.flag)+','+JSON.stringify(b.children)+')');
    else {const [[,meta],[,mark],[,ty]]=b.reads;arms.push(id+' => check_guard(row,'+target+'::f_'+b.name+',|v|'+target+'::narrowed_'+b.name+'(v).map(|r|r.is_some_and(|w|std::ptr::eq(w.value(),v))),'+[meta,mark,ty].map(v=>JSON.stringify(v)).join(',')+')');}
  }
  return `use std::{cell::RefCell,io::{self,Read},rc::Rc};use serde_json::{Value as Json,json};pub use ported_runtime::{data_values,native_property_values};use data_values::{Value as V,Object};
use ported_runtime::{native_callback_exception::CallbackException as ErrValue,error_classes::NativeCause,public_types::Unknown,wire::WireText};
use native_property_values::{PropertyValue as P,PropertyKey,RowInputError};${modules.join('\n')}
fn array(v:Vec<V>)->V{V::Array(Rc::new(RefCell::new(v)))}fn obj(props:Vec<(&str,V)>)->V{let mut o=Object::default();for(k,v)in props{o.set(k.encode_utf16().collect(),v);}V::Object(Rc::new(RefCell::new(o)))}
fn check_flat(row:&Json,f:fn(&V)->Result<V,RowInputError>,flag:&str,children:&str){
let mode=row["mode"].as_str().unwrap();let leaf=obj(vec![]);let group=obj(vec![(flag,V::Bool(true)),(children,array(vec![leaf.clone()]))]);
let outer=obj(vec![(flag,if mode=="false-group"{V::Number(0.0)}else{obj(vec![])}),(children,if mode=="non-array"{V::Text(vec![9])}else{array(vec![group.clone(),leaf.clone()])})]);
let input=array(match mode{"empty"=>vec![],"plain"=>vec![leaf.clone()],_=>vec![outer.clone(),group.clone(),leaf.clone()]});
let V::Array(out)=f(&input).unwrap() else{panic!()};let V::Array(other)=f(&input).unwrap() else{panic!()};let V::Array(orig)=input else{panic!()};
let ids:Vec<_>=out.borrow().iter().map(|x|[&leaf,&group,&outer].iter().position(|v|matches!((x,v),(V::Object(a),V::Object(b)) if Rc::ptr_eq(a,b))).unwrap()).collect();
assert_eq!(json!(ids),row["result"]);assert_eq!(!Rc::ptr_eq(&out,&other)&&!Rc::ptr_eq(&out,&orig),row["fresh"]);}
fn check_guard(row:&Json,f:fn(&P)->Result<bool,ErrValue>,witness:impl Fn(&P)->Result<bool,ErrValue>,meta:&str,mark:&str,ty:&str){
let mode=row["mode"].as_str().unwrap().to_string();let get_mode=mode.clone();let log=Rc::new(RefCell::new(Vec::new()));let events=log.clone();let cause=NativeCause::new(42u8);let saved=cause.clone();
let keys=[meta,mark,ty].map(|s|s.encode_utf16().collect::<Vec<_>>());let subject=P::reference(mode=="function",move|key|{
let field=match key {PropertyKey::Text(k) if k==keys[0]=>"meta",PropertyKey::RegisteredSymbol(k) if k==keys[1]=>"mark",PropertyKey::Text(k) if k==keys[2]=>"type",_=>panic!()};
events.borrow_mut().push(field);if get_mode==format!("throw-{field}"){return Err(ErrValue::new(saved.clone(),|_|unreachable!()));}
Ok(match field{"meta"=>if get_mode=="null-meta"{P::null()}else{P::reference(get_mode=="function-meta",|_|unreachable!())},
"mark"=>P::boolean(get_mode!="absent"&&get_mode!="string-key"),_=>if get_mode=="bad-type"{P::null()}else{P::text(WireText::from("kind"))}})});
let x=match mode.as_str(){"undefined"=>P::undefined(),"null"=>P::null(),"number"=>P::primitive(Unknown::Number(5.0)).unwrap(),"symbol"=>P::primitive(Unknown::Symbol(Rc::new(()))).unwrap(),_=>subject};
let value=|r:Result<bool,ErrValue>|match r{Ok(b)=>json!(b),Err(e)=>{assert!(e.cause().identical(&cause));json!("thrown")}};
assert_eq!(value(f(&x)),row["value"]);assert_eq!(json!(*log.borrow()),row["events"]);log.borrow_mut().clear();assert_eq!(value(witness(&x)),row["value"]);assert_eq!(json!(*log.borrow()),row["events"]);}
fn main(){let mut text=String::new();io::stdin().read_to_string(&mut text).unwrap();for row in &serde_json::from_str::<Vec<Json>>(&text).unwrap(){match row["id"].as_str().unwrap(){${arms.join(',')},_=>panic!()}}}
`;
}
test('Windows compares original profile collectors and protocol observations',{skip:process.platform!=='win32',timeout:600000},()=>{
  const root=fileURLToPath(new URL('../',import.meta.url)),read=p=>readFileSync(join(root,p)),rows=JSON.parse(read('upstream/translated.json')).importModules;
  const cases=profileCases(rows,read);assert.ok(cases.length>=24);
  const dir=mkdtempSync(join(tmpdir(),'native-profile-'));try{
    mkdirSync(join(dir,'src'));writeFileSync(join(dir,'src/main.rs'),profileProbe(rows,root));
    writeFileSync(join(dir,'Cargo.toml'),'[package]\nname="native-profile-bodies-check"\nversion="0.0.0"\nedition="2021"\n[dependencies]\nserde_json="1"\nported-runtime={path='+JSON.stringify(join(root,'runtime').replaceAll('\\','/'))+'}\n');
    const built=spawnSync('cargo',['run','--offline','--quiet'],{cwd:dir,input:JSON.stringify(cases),encoding:'utf8',timeout:560000,env:{...process.env,CARGO_TARGET_DIR:process.env.CARGO_TARGET_DIR??join(root,'runtime','target')}});
    assert.equal(built.status,0,built.error?.message??built.stderr);
  }finally{rmSync(dir,{recursive:true,force:true});}
});
