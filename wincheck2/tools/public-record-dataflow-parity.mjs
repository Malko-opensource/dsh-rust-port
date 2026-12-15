// Build observations from the fixed declarations. Follow the exact original
// lexical bindings that the compiler resolved; do not evaluate module startup.
import ts from 'typescript';
import {units} from './language.mjs';
import {referenceBytes} from './reference-values.mjs';

export function dataflowOriginals(rows,read=referenceBytes){
  const functions=new Map(),files=new Map();
  for(const r of rows)for(const f of r.functions)if(f.dataflow)functions.set(r.path+'#'+f.name,[r,f]);
  const compiled=new Map();
  function lookup(path,name){
    const key=path+'#'+name;if(compiled.has(key))return compiled.get(key);
    const pair=functions.get(key);if(!pair)throw Error('Missing pinned callee '+key);
    const [r,f]=pair;if(!files.has(path))files.set(path,ts.createSourceFile(path,read(r).toString('utf8'),ts.ScriptTarget.Latest,true));
    const n=files.get(path).statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text===name&&s.getStart()===f.start&&s.end===f.end);
    if(!n)throw Error('Pinned dataflow declaration differs '+key);
    const body=ts.transpileModule(n.getText().replace(/^export\s+/,''),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
    const deps=f.bindings??[];
    const fx=Function(...deps.map(b=>b.local),'"use strict";\n'+body+'\nreturn '+name)(...deps.map(b=>lookup(b.path,b.name)));
    compiled.set(key,fx);return fx;
  }
  return lookup;
}
const rt=s=>s.replaceAll('super::','ported_runtime::public_types::').replaceAll('crate::','ported_runtime::');
const u=s=>String.fromCharCode(...s);
const error=e=>({error:[e.name,units(e.message)]});
function nominal(f,fn,direct){
  const number=f.params[0]==='f64'||f.nominal?.primitive==='Number',unknown=f.params[0].endsWith('::Unknown');
  const branded=f.kind==='nominal-call'&&!['f64','crate::wire::WireText'].includes(f.params[0]);
  const label=[76,0xd800],strings=[[],[97],[0xd800],[0xdc00],...[255,256,257,16383,16384,16385].map(n=>Array(n).fill(0xd83d))];
  const inputs=number?['0','-0','1','2','0.5','9007199254740991','9007199254740992','-1','NaN','Infinity','-Infinity']:strings.map(s=>({s})).concat(unknown?[{k:'null'},{k:'boolean'},{k:'object'},{k:'undefined'}]:[]);
  const native=number?'v.as_str().unwrap().parse::<f64>().unwrap()':unknown?'&match v["k"].as_str(){Some("null")=>Unknown::Null,Some("boolean")=>Unknown::Boolean(false),Some("undefined")=>Unknown::Undefined,Some("object")=>Unknown::Object(Rc::new(())),_=>Unknown::Text(unit_text(&v["s"]))}':'&unit_text(&v["s"])';
  const parameter=branded?(number?'&'+rt(f.params[0])+'::from('+native+')':'&'+rt(f.params[0])+'::from(unit_text(&v["s"]))'):native;
  const params=f.kind==='nominal-call'?parameter:parameter+',&WireText(vec!['+label.join(',')+'])';
  const callee=direct+(f.kind==='nominal-call'?'':'::<()>');
  return {inputs,expected:fn?inputs.map(v=>{
    const x=number?Number(v):v.s?u(v.s):({boolean:false,null:null,object:{}})[v.k];
    try{const result=fn(x,u(label));return {ok:number?String(result):units(result)};}catch(e){return error(e);}
  }):[],arm:'match '+callee+'('+params+'){Ok(q)=>json!({"ok":'+(number?'q.value().to_string()':'q.value().0')+'}),Err(e)=>flow_err(e)}'};
}
function dictionary(f,fn,direct){
  const define=f.kind==='dictionary-define',keys=['__proto__','constructor','4','01','4294967295','1','\ud800','__proto__'];
  if(define)return {inputs:[keys.map(units)],expected:fn?[(()=>{
    const o={},a={},b={};keys.forEach((k,i)=>fn(o,k,i===keys.length-1?b:a));
    return [Object.keys(o).map(units),o.__proto__===b,o.constructor===a,...['enumerable','configurable','writable'].map(k=>Object.getOwnPropertyDescriptor(o,'__proto__')[k])];
  })()]:[],arm:`{let d=Dictionary::new();let a=Rc::new(());let b=Rc::new(());let keys=v.as_array().unwrap();for(i,k)in keys.iter().enumerate(){${direct}(&d,&unit_text(k),if i+1==keys.len(){b.clone()}else{a.clone()});}
  let own=|k:&str,m:&Rc<()>|matches!(d.get_own(&wire(k).0),MaybeMissing::Present(found) if Rc::ptr_eq(&found,m));
  let ordered:Vec<_>=d.readonly().keys().into_iter().map(|k|k.0).collect();let proto=own("__proto__",&b);let ordinary=own("constructor",&a);
  let mutable=d.delete(&wire("__proto__").0);d.set(wire("constructor"),b.clone());
  json!([ordered,proto,ordinary,ordered.contains(&wire("__proto__").0),mutable,own("constructor",&b)])}`};
  const inputs=[0,1,2].flatMap(mode=>[false,true].map(fail=>({mode,fail})));
  return {inputs,expected:fn?inputs.map(({mode,fail})=>{
    const d={},val={},marker={},key='__proto__',path='path\ud800',calls=[];
    if(mode)Object.defineProperty(d,key,{value:mode===1?undefined:val});
    function read(x,key){calls.push([x===val,x===undefined,units(key)]);if(fail)throw marker;return val;}
    let out;try{const r=fn(d,key,path,read);out=r===val?'same':'undefined';}catch(e){out=e===marker?'thrown':'wrong';}
    return [calls,out];
  }):[],arm:`{let d=Dictionary::new();let x=Unknown::Object(Rc::new(()));let mode=v["mode"].as_u64().unwrap();if mode!=0{d.set(wire("__proto__"),if mode==1{Unknown::Undefined}else{x.clone()})}
    let mut trace=Vec::new();let e=Rc::new(());let mut p=wire("path");p.0.push(0xd800);
    let q=${direct}(&d,&wire("__proto__"),&p,&mut |arg,key|{trace.push(json!([arg.same_value(&x),matches!(arg,Unknown::Undefined),key.0]));if v["fail"]==true{Err(e.clone())}else{Ok(x.clone())}});
    let state=match q{Ok(MaybeUndefined::Value(y)) if y.same_value(&x)=>"same",Ok(MaybeUndefined::Undefined)=>"undefined",Err(y) if Rc::ptr_eq(&e,&y)=>"thrown",_=>"wrong"};json!([trace,state])}`};
}
function record(f,fn,direct,types){
  const by=new Map(types.flatMap(row=>row.types.filter(t=>t.fields).map(t=>[rt(t.rust),t])));
  function ctor(name,overrides){
    const shape=by.get(name.split('<')[0]);if(!shape)throw Error('Missing dataflow probe type '+name);
    const args=shape.fields.map(field=>{
      if(Object.hasOwn(overrides,field.name))return overrides[field.name];
      if(field.optional)return 'MaybeMissing::Missing';
      if(field.rust==='f64')return '1.0';if(field.rust==='bool')return 'false';if(field.rust==='crate::wire::WireText')return 'wire("t")';
      if(field.stringAccess==='as_str')return rt(field.rust)+'::ALL[0]';
      throw Error('Unseeded field '+shape.name+'.'+field.name);
    });return '<'+name+'>::new('+args.join(',')+')';
  }
  const input=rt(f.params[0]),entry=by.get(input.split('<')[0]);
  if(f.name==='goalRef'){
    const inputs=[0,-1,1.5,4294967297];return {inputs,expected:fn?inputs.map(revision=>{const a={id:'g',revision,objective:'t',phase:'active',maxGoalRounds:1,roundsStarted:1,createdAt:1,updatedAt:1,activation:'armed'},out=fn(a);return [units(out.id),out.revision,out===a];}):[],
      arm:'{let a='+ctor(input,{id:'wire("g").into()',revision:'v.as_f64().unwrap()'})+';let out='+direct+'(&a).unwrap();json!([out.f_id().value().0,out.f_revision(),Rc::ptr_eq(&a.object_identity(),&out.object_identity())])}'};
  }
  const kinds={clientRemoteObject:[],clientInternalProperty:['value'],clientProperty:['value','get','set','symbol']},fields=kinds[f.name];
  if(!fields)throw Error('Missing pinned record transform parity '+f.name);
  const generic=input.includes('<')?input.slice(input.indexOf('<')+1,-1):undefined;
  const inner=t=>rt(t).replace('P_0',generic??'P_0').replace(/^ported_runtime::public_types::MaybeMissing<(.*)>$/,'$1');
  const remote=fields.length?inner(entry.fields.find(x=>x.name===fields[0]).rust):input;
  const remoteType=by.get(remote.split('<')[0]);
  const desc=inner(remoteType.fields.find(x=>x.name==='descriptor').rust);
  const ref=inner(remoteType.fields.find(x=>x.name==='object').rust).replace('P_0',remote.slice(remote.indexOf('<')+1,-1));
  const scenarios=[0,1,2,3];const inputs=scenarios;
  function observe(x,src){return [x===src,x.descriptor===src.descriptor,Object.hasOwn(x,'object')?[units(x.object.handle),x.object===src.object]:null,Object.hasOwn(x,'semanticReference')];}
  const expected=fn?inputs.map(mode=>{
    const r={descriptor:{type:'object'},...(mode>1?{object:{handle:mode===2?'h':''}}:{})};
    const a=fields.length?{name:'n',...(fields.length>1?{configurable:false,enumerable:true,writable:false}:{}),...(mode?Object.fromEntries(fields.map(k=>[k,r])):{})}:r;
    try{const q=fn(a);return fields.length?[q.name,q===a,...fields.map(k=>Object.hasOwn(q,k)?observe(q[k],r):null),...(fields.length>1?[q.configurable,q.enumerable,q.writable,q.value!==q.get]:[])]:observe(q,r);}catch(e){return error(e);}
  }):[];
  const remoteExpr=ctor(remote,{descriptor:'desc.clone()',object:'if mode>1{MaybeMissing::Present('+ctor(ref,{handle:'wire(if mode==2{"h"}else{""}).into()'})+')}else{MaybeMissing::Missing}'});
  const initial=fields.length?ctor(input,{name:'wire("n")',...Object.fromEntries(fields.map(k=>[k,'if mode>0{MaybeMissing::Present(r.clone())}else{MaybeMissing::Missing}'])),configurable:'false',enumerable:'true',writable:'MaybeMissing::Present(false)'}):'r.clone()';
  function observed(v){
    return `{let z=${v};let obj=match z.f_object(){MaybeMissing::Missing=>J::Null,MaybeMissing::Present(o)=>{let old=match r.f_object(){MaybeMissing::Present(p)=>p,_=>unreachable!()};json!([o.f_handle().value().0,Rc::ptr_eq(&old.object_identity(),&o.object_identity())])}};json!([Rc::ptr_eq(&z.object_identity(),&r.object_identity()),z.f_descriptor().same_object(&desc),obj,matches!(z.f_semanticReference(),MaybeMissing::Present(_))])}`;
  }
  const more=fields.length>1?',[q.f_configurable(),q.f_enumerable(),matches!(q.f_writable(),MaybeMissing::Present(true)),match (q.f_value(),q.f_get()){(MaybeMissing::Present(x),MaybeMissing::Present(y))=>!x.same_object(&y),_=>false}].map(|v|json!(v))':'';
  const result=fields.length?`{let mut a=vec![json!(String::from_utf16(&q.f_name().0).unwrap()),json!(Rc::ptr_eq(&q.object_identity(),&a.object_identity()))];a.extend([${fields.map(k=>'match q.f_'+k+'(){MaybeMissing::Present(z)=>'+observed('z')+',_=>J::Null}').join(',')}]);${more?'a.extend('+more.slice(1)+');':''}J::Array(a)}`:observed('q');
  return {inputs,expected,arm:`{let mode=v.as_u64().unwrap();let desc=${ctor(desc,{})};let r=${remoteExpr};let a=${initial};match ${direct}(&a){Ok(q)=>${result},Err(e)=>flow_err(e)}}`};
}
export function dataflowCases(f,fn,direct,types){
  if(f.kind.startsWith('nominal-'))return nominal(f,fn,direct);
  if(f.kind.startsWith('dictionary-'))return dictionary(f,fn,direct);
  if(f.kind==='record-transform')return record(f,fn,direct,types);
  throw Error('Unknown published dataflow function '+f.name);
}
export const dataflowProbeSupport=`
use ported_runtime::public_types::{Unknown,Dictionary,MaybeUndefined};
fn unit_text(v:&J)->WireText{WireText(v.as_array().unwrap().iter().map(|x|u16::try_from(x.as_u64().unwrap()).unwrap()).collect())}
fn flow_err(e:ported_runtime::public_record_consumers::Rejection)->J{json!({"error":[e.name,e.message.0]})}
`;
