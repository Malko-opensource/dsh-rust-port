import ts from 'typescript';
import {referenceBytes} from './reference-values.mjs';
import {units} from './language.mjs';

const root='packages/experimental/inspector/src/shared/';
const paths={remote:root+'cdp/remote-object.ts',error:root+'cdp/errors.ts',cmd:root+'bridge/messages/runtime/commands.ts',
  json:root+'json.ts',reply:'apps/desktop-host/src/types.ts'};
// These paths identify independent upstream fixtures. The compiler has no
// product-specific names or paths.
function checkOriginalBound(row){
  const original=ts.createSourceFile(row.path,referenceBytes(row).toString('utf8'),ts.ScriptTarget.Latest,true);
  const d=original.statements.find(n=>ts.isInterfaceDeclaration(n)&&n.name.text==='RuntimeBackendObjectReference');
  if(!d)throw Error('Missing original handle template');
  const file='bound.ts',data=d.getText(original)+'\ntype Good=RuntimeBackendObjectReference<"valid">;\ntype Bad=RuntimeBackendObjectReference<boolean>;',
    opts={strict:true,noLib:true,noResolve:true};
  const source=ts.createSourceFile(file,data,ts.ScriptTarget.Latest,true);
  const host=ts.createCompilerHost(opts);host.getSourceFile=p=>p===file?source:undefined;
  const diagnostics=ts.createProgram([file],opts,host).getSemanticDiagnostics(source);
  if(diagnostics.length!==1||diagnostics[0].code!==2344||diagnostics[0].start<data.indexOf('type Bad'))throw Error('Pinned generic string constraint differs');
}
export function collectionProbe(manifest,{observe=true}={}){
  const rows=Object.fromEntries(Object.entries(paths).map(([key,p])=>{const r=manifest.publicTypeModules.find(m=>m.path===p);if(!r)throw Error('Missing fixture '+p);return [key,r];}));
  function metadata(key,name){const t=rows[key].types.find(t=>t.name===name);if(!t)throw Error('Missing '+name);return t;}
  const record=metadata('cmd','ClientRuntimeGetPropertiesCommand'),reply=metadata('reply','SharedTextureMainReply');
  const tag=(fields,n)=>fields.find(f=>f.name===n).rust.replace('crate::','ported_runtime::');
  const member=(fields,n)=>{const f=fields.find(f=>f.name===n);if(f.domain?.length!==1)throw Error('Expected one tag: '+n);return f.domain[0];};
  const op=member(record.fields,'op'),replyTag=member(reply.fields,'type');
  let expected;
  if(observe){
    checkOriginalBound(rows.remote);
    // Build the reference program with the pinned original type declarations.
    const originals=Object.entries(rows).map(([key,row])=>{
      const file=ts.createSourceFile(row.path,referenceBytes(row).toString('utf8'),ts.ScriptTarget.Latest,true);
      const types=file.statements.filter(s=>ts.isTypeAliasDeclaration(s)||ts.isInterfaceDeclaration(s)).map(s=>s.getText(file)).join('\n');
      return 'namespace Ref_'+key+'{'+types+'}';
    }).join('\n');
    const code=originals+`
    export function compute(){
      const generic:Ref_remote.RuntimeBackendObjectReference<"handle">={handle:"handle"};
      const command:Ref_cmd.ClientRuntimeGetPropertiesCommand={handle:"handle" as any,op:`+JSON.stringify(op)+`};
      const base:Ref_cmd.ClientRuntimeGetPropertiesCommand=command;
      const callFrames:Ref_error.RuntimeCallFrame[]=[];
      const parent:Ref_error.RuntimeStackTrace={callFrames};const child:Ref_error.RuntimeStackTrace={callFrames,parent};
      const object:Ref_json.InspectorJsonObject={};const values=object as Record<string,Ref_json.InspectorJsonValue>;
      values["b"]=null;values["10"]="ten";values["2"]="two";values["01"]="zero";values["\\ud800"]="surrogate";
      values["10"]="replaced";
      const ref:Ref_json.InspectorJsonValue=object;
      const known=new Set();const missing:Ref_reply.SharedTextureMainReply={type:`+JSON.stringify(replyTag)+`,requestId:0};
      const present:Ref_reply.SharedTextureMainReply={...missing,value:undefined};
      const held:Ref_reply.SharedTextureMainReply={...missing,value:known};
      return [generic.handle,base===command,child.parent===parent,child.callFrames===parent.callFrames,
        ref===object,Object.keys(values).map(s=>Array.from({length:s.length},(_,i)=>s.charCodeAt(i))),values["10"],
        Object.hasOwn(missing,"value"),Object.hasOwn(present,"value"),present.value===undefined,held.value===known,
        Object.is(-0,0),Object.is(NaN,NaN)];
    }`;
    const js=ts.transpileModule(code,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.CommonJS}}).outputText;
    const exp={};Function('exports',js)(exp);expected=exp.compute();
  }
  const path=(key,n)=>'ported_runtime::public_types::'+rows[key].module+'::T_'+n;
  const src=`use ported_runtime::public_types::{Dictionary,JsonPrimitive,RecursiveValue,ReadonlyArray,MaybeMissing::{Missing,Present},Unknown};
use ported_runtime::wire::WireText;use std::rc::Rc;
fn wire(s:&str)->WireText{WireText(s.encode_utf16().collect())}
type Cmd=`+path('cmd','ClientRuntimeGetPropertiesCommand')+`;type Trace=`+path('error','RuntimeStackTrace')+`;
type Reply=`+path('reply','SharedTextureMainReply')+`;type JsonObject=`+path('json','InspectorJsonObject')+`;
fn main(){
  let handle=`+path('remote','RuntimeBackendObjectReference')+`::<WireText>::new(wire("handle"));
  let cmd=Cmd::new(wire("handle").into(),Missing,Missing,Missing,Missing,`+tag(record.fields,'op')+'::from_units(&['+units(op)+`]).unwrap());
  let base=cmd.as_base();
  let frames=ReadonlyArray::new(vec![]);let parent=Trace::new(Missing,frames.clone(),Missing);
  let child=Trace::new(Missing,frames,Present(parent.clone()));
  let values=Dictionary::new();let object:JsonObject=values.readonly();let shared=RecursiveValue::Object(object.clone());
  for(k,v)in [("b",""),("10","ten"),("2","two"),("01","zero")] {values.set(wire(k),if k=="b"{RecursiveValue::Primitive(JsonPrimitive::Null)}else{RecursiveValue::Primitive(JsonPrimitive::Text(wire(v)))})}
  values.set(WireText(vec![55296]),RecursiveValue::Primitive(JsonPrimitive::Text(wire("surrogate"))));
  values.set(wire("10"),RecursiveValue::Primitive(JsonPrimitive::Text(wire("replaced"))));
  let tag=`+tag(reply.fields,'type')+'::from_units(&['+units(replyTag)+`]).unwrap();
  let none=Reply::new(tag,0.,Missing,Missing);let present=Reply::new(tag,0.,Present(Unknown::Undefined),Missing);
  let marker=Unknown::Object(Rc::new(vec![1,2,3]));let held=Reply::new(tag,0.,Present(marker.clone()),Missing);
  println!("{}",serde_json::json!([String::from_utf16(&handle.f_handle().0).unwrap(),Rc::ptr_eq(&base.object_identity(),&cmd.object_identity()),
   matches!(child.f_parent(),Present(ref p) if p.same_object(&parent)),child.f_callFrames().same_array(&parent.f_callFrames()),
   matches!(shared,RecursiveValue::Object(ref s) if s.same_object(&object)),object.keys().iter().map(|k|&k.0).collect::<Vec<_>>(),
   match object.get_own(&wire("10").0){Present(RecursiveValue::Primitive(JsonPrimitive::Text(s)))=>String::from_utf16(&s.0).unwrap(),_=>unreachable!()},
   matches!(none.f_value(),Present(_)),matches!(present.f_value(),Present(_)),matches!(present.f_value(),Present(Unknown::Undefined)),
   matches!(held.f_value(),Present(v) if v.same_value(&marker)),Unknown::Number(-0.0).same_value(&Unknown::Number(0.0)),
   Unknown::Number(f64::NAN).same_value(&Unknown::Number(f64::NAN))]));
}`;
  const invalid='fn main(){let _='+path('remote','RuntimeBackendObjectReference')+'::<bool>::new(false);}';
  return {source:src,invalid,expected};
}
