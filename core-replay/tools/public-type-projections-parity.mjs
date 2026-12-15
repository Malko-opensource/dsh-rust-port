import ts from 'typescript';
import {referenceBytes} from './reference-values.mjs';

const paths={
  text:'packages/connector/cli-account/src/types.ts',
  localized:'packages/util/package-manifest/src/types.ts',
  resolver:'packages/document/office-kit/src/locate.ts',
  warn:'packages/spill/spill-local/src/cleanup.ts',
  value:'packages/util/values/src/index.ts',
};
export function projectionProbe(manifest,{observe=true,checkSource=observe,read=referenceBytes}={}){
  const rows=Object.fromEntries(Object.entries(paths).map(([k,p])=>{
    const m=manifest.publicTypeModules.find(r=>r.path===p);
    if(!m)throw Error('Missing public type projection '+p);return [k,m];
  }));
  const names={text:'CliAccountText',localized:'LocalizedText',resolver:'EnginePackageResolver',warn:'WarnFn',value:'JsonValue'};
  let expected;
  if(checkSource||observe){
    const body=Object.entries(rows).map(([k,r])=>{
      const f=ts.createSourceFile(r.path,read(r).toString('utf8'),ts.ScriptTarget.Latest,true);
      const n=f.statements.find(s=>ts.isTypeAliasDeclaration(s)&&s.name.text===names[k]);
      if(!n)throw Error('Missing pinned declaration '+r.path+'#'+names[k]);return n.getText(f);
    }).join('\n')+`
    export function observe(){
      const receiver={}, payload={}, marks:(boolean|number)[][]=[];
      const resolve:EnginePackageResolver=function(this:unknown,k:string){marks.push([this===receiver,arguments.length,arguments[1]===payload]);return k;};
      const lookup=resolve;
      const message=Reflect.apply(lookup,receiver,["\\ud800",payload]);
      const params:Record<string,string>={k:"v"};
      const local:CliAccountText<string>=function(k,p){marks.push([arguments.length,p===undefined,p===params]);return k;};
      local("missing");local("supplied",undefined);local("value",params);
      const warn:WarnFn=function(){return payload;};const value=Reflect.apply(warn,undefined,["x"]) as unknown;
      const bad:WarnFn=()=>{throw payload};let thrown=false;try{bad("x")}catch(e){thrown=e===payload;}
      const a:JsonValue[]=[];a.length=3;a[2]="x";const d:{[key:string]:JsonValue}={};
      Object.defineProperty(d,"__proto__",{enumerable:true,writable:true,configurable:true,value:a});
      const alias=d["__proto__"];a[2]="y";
      return [resolve===lookup,message.charCodeAt(0),marks,value===payload,thrown,a===alias,0 in a,a.length,a[2],Object.keys(d)];
    }`;
    const file='public-projection-probe.ts',opts={strict:true,types:[],lib:['lib.es2022.d.ts'],module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,noEmit:true};
    const compiler=ts.createCompilerHost(opts),get=compiler.getSourceFile.bind(compiler);
    compiler.getSourceFile=(path,...args)=>path===file?ts.createSourceFile(path,body,opts.target,true):get(path,...args);
    const diagnostics=ts.getPreEmitDiagnostics(ts.createProgram([file],opts,compiler));
    if(diagnostics.length)throw Error(ts.formatDiagnostics(diagnostics,compiler));
    if(observe){const js=ts.transpileModule(body,{compilerOptions:opts}).outputText,exports={};
      Function('exports',js)(exports);expected=exports.observe();}
  }
  const type=k=>'ported_runtime::public_types::'+rows[k].module+'::T_'+names[k];
  return {expected,source:`use ported_runtime::{public_types::*,wire::WireText};
use serde_json::{json,Value};
use std::{rc::Rc,cell::RefCell};
fn wire(s:&str)->WireText{WireText(s.encode_utf16().collect())}
fn main(){
 let receiver=Unknown::Object(Rc::new(()));let payload=Unknown::Object(Rc::new(()));
 let marks=Rc::new(RefCell::new(Vec::<Value>::new()));let trace=marks.clone();let this=receiver.clone();let captured=payload.clone();
 let resolve=${type('resolver')}::bind(move|r,(k,),extra|{trace.borrow_mut().push(json!([r.same_value(&this),1+extra.len(),extra[0].same_value(&captured)]));Ok(k)});
 let lookup=resolve.clone();let out=lookup.call(receiver,(WireText(vec![0xd800]),),vec![payload.clone()]).ok().unwrap();
 let params=Dictionary::new();params.set(wire("k"),wire("v"));let readonly=params.readonly();let same=readonly.clone();let trace=marks.clone();
 let local=${type('text')}::<WireText>::bind(move|_,(k,),args|{let v=match args{
 OptionalArgument::Omitted=>json!([1,true,false]),
 OptionalArgument::Supplied(MaybeUndefined::Undefined,extra)=>json!([2+extra.len(),true,false]),
 OptionalArgument::Supplied(MaybeUndefined::Value(x),extra)=>json!([2+extra.len(),false,x.same_object(&same)])};
 trace.borrow_mut().push(v);Ok(${type('localized')}::V0(k))});
 for (key,arg) in [("missing",OptionalArgument::Omitted),("supplied",OptionalArgument::Supplied(MaybeUndefined::Undefined,vec![])),("value",OptionalArgument::Supplied(MaybeUndefined::Value(readonly),vec![]))]{local.call(Unknown::Undefined,(wire(key),),arg).ok().unwrap();}
 let copy=payload.clone();let warn=${type('warn')}::bind(move|_,_,_|Ok(IgnoredReturn(copy.clone())));
 let v=warn.call(Unknown::Undefined,(wire("x"),),vec![]).ok().unwrap();
 let copy=payload.clone();let bad=${type('warn')}::bind(move|_,_,_|Err(copy.clone()));
 let thrown=bad.call(Unknown::Undefined,(wire("x"),),vec![]).err().unwrap();
 let a=NativeArray::new(vec![MaybeMissing::Missing,MaybeMissing::Missing,MaybeMissing::Present(${type('value')}::Primitive(JsonPrimitive::Text(wire("x"))))]);
 let d=Dictionary::new();d.set(wire("__proto__"),${type('value')}::Array(a.clone()));let data:${type('value')}=${type('value')}::Object(d.clone());
 let alias=match &data{${type('value')}::Object(x)=>match x.get_own(&wire("__proto__").0){MaybeMissing::Present(${type('value')}::Array(a))=>a,_=>unreachable!()},_=>unreachable!()};
 let mut slots=a.slots();slots[2]=MaybeMissing::Present(${type('value')}::Primitive(JsonPrimitive::Text(wire("y"))));a.replace_slots(slots);
 let last=match alias.slot(2){MaybeMissing::Present(${type('value')}::Primitive(JsonPrimitive::Text(s)))=>String::from_utf16(&s.0).unwrap(),_=>unreachable!()};
 let keys=d.readonly().keys().into_iter().map(|s|String::from_utf16(&s.0).unwrap()).collect::<Vec<_>>();
 println!("{}",json!([resolve.same_reference(&lookup),out.0[0],*marks.borrow(),v.0.same_value(&payload),thrown.same_value(&payload),a.same_array(&alias),matches!(alias.slot(0),MaybeMissing::Present(_)),alias.slot_length(),last,keys]));
}`};
}
