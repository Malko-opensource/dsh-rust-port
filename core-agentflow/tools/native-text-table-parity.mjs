import {createContext,Script} from 'node:vm';
import {isDeepStrictEqual} from 'node:util';
import {basename,dirname} from 'node:path/posix';
import ts from 'typescript';
import {nativeTextTables} from './native-text-tables.mjs';
import {referenceBytes} from './reference-values.mjs';
import {rustString} from './contracts.mjs';
import {units} from './language.mjs';
import {blob} from './native-host-types.mjs';

export function verifyNativeTextTables(manifest,read,tracked){
  const rows=manifest.nativeTextTableModules,inputs=manifest.nativeTextTableInputs;
  const sources=new Map(),packages=new Map(),rustSources=new Map();
  for(const input of inputs){
    const bytes=Buffer.from(read(input.source));
    if(sources.has(input.path)||input.source!=='upstream/native-text-tables/'+input.path||input.gitBlob!==blob(bytes)||tracked&&tracked.get(input.path)?.blob!==input.gitBlob)throw Error('Invalid text table snapshot '+input.path);
    sources.set(input.path,bytes);
    if(basename(input.path)==='package.json'){
      const pkg=JSON.parse(bytes);packages.set(pkg.name,{root:dirname(input.path),exports:pkg.exports});
    }
  }
  for(const r of [...manifest.nativeContracts,...manifest.publicTypeModules]){
    if(sources.has(r.path))rustSources.set(r.target,read(r.target));
  }
  const result=nativeTextTables(sources,{eligible:new Set(rows.map(r=>r.path)),packages,registries:manifest,rustSources});
  const needed=new Set(rows.flatMap(r=>[r.path,...r.dependencies]));
  if(result.modules.size!==rows.length||needed.size!==sources.size||[...needed].some(p=>!sources.has(p)))throw Error('Missing native text table input or module');
  for(const row of rows)if(!isDeepStrictEqual(result.modules.get(row.path),row))throw Error('Native text table proof mismatch '+row.path);
  for(const [target,code] of result.files)if(Buffer.from(read(target)).toString()!==code)throw Error('Native text table Rust mismatch '+target);
  return {modules:rows.length,functions:rows.reduce((s,r)=>s+r.functions.length,0)};
}

const ordinary='a\u0000\ud800😀\udfff';
function vectors(row,fn){
  const out=[];
  const args=fn.params.map((p,i)=>p.keyType?row.types.find(t=>t.name===p.keyType).keys[0]:i?ordinary+'#'+i:ordinary);
  out.push({args});
  for(const [i,p] of fn.params.entries()){
    for(const value of p.keyType?row.types.find(t=>t.name===p.keyType).keys.slice(1):p.optional?[undefined,'']:['']){
      out.push({args:args.map((v,j)=>i===j?value:v)});
    }
  }
  const entries=(fn.test?fn.no:fn.yes).filter(f=>row.tables.some(t=>t.public&&t.name===f.table));
  for(const field of entries.filter(f=>f.arguments)){
    for(const change of ['replace','inherit','not-callable','getter-throws'])out.push({args,field,change});
  }
  const methods=entries.filter(f=>f.arguments);
  if(methods.length>=2&&methods[0].table!==methods[1].table){
    for(const change of ['update-next','preempt'])out.push({args,field:methods[0],next:methods[1],change});
  }
  if(fn.test){
    const data=fn.yes.find(f=>!f.arguments&&row.tables.some(t=>t.public&&t.name===f.table));
    if(data)out.push({args:args.map((v,i)=>fn.params[i].name===fn.test?undefined:v),field:data,change:'data'});
  }
  return out;
}

export const nativeTextTableCaseCount=rows=>rows.reduce((sum,r)=>sum+r.functions.reduce((n,f)=>n+vectors(r,f).length,0),0);

const displayValue=v=>typeof v==='string'?units(v):v===undefined?'undefined':typeof v;
function fixtureExports(row,read){
  const context=createContext({},{codeGeneration:{strings:false,wasm:false}});
  const js=ts.transpileModule(read(row).toString(),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText;
  const file=ts.createSourceFile(row.path,js,ts.ScriptTarget.ES2022,true,ts.ScriptKind.JS),spans=[],names=[];
  for(const stmt of file.statements){
    const modifier=stmt.modifiers?.find(m=>m.kind===ts.SyntaxKind.ExportKeyword);
    if(!modifier)continue;
    spans.push([modifier.getStart(),modifier.end]);
    if(ts.isFunctionDeclaration(stmt))names.push(stmt.name.text);
    else if(ts.isVariableStatement(stmt))names.push(...stmt.declarationList.declarations.map(d=>d.name.text));
    else throw Error('Unexpected original export in text table '+row.path);
  }
  let body=js;for(const [start,end] of spans.reverse())body=body.slice(0,start)+body.slice(end);
  const script='(function(){"use strict";\n'+body+'\nreturn {'+names.map(n=>'get '+JSON.stringify(n)+'(){return '+n+'}').join(',')+'} })()';
  return new Script(script,{filename:row.path}).runInContext(context,{timeout:1000});
}
// Only the inputs and names are shared with the Rust generator. Run the full
// original TS module in a fresh realm for each case, including its initializers.
export function nativeTextTableReference(rows,read=referenceBytes){
  const out=[];
  for(const row of rows)for(const fn of row.functions)for(const v of vectors(row,fn)){
    const exports=fixtureExports(row,read),trace=[];
    if(v.change){
      const obj=exports[v.field.table],key=v.field.property,observer=function(...args){
        trace.push([this===obj,args.map(units)]);return 'changed';
      };
      if(v.next){
        const later=exports[v.next.table],laterKey=v.next.property;
        Object.defineProperty(later,laterKey,{configurable:true,get(){trace.push('next');return observer;}});
        Object.defineProperty(obj,key,{get(){
          trace.push('first');
          if(v.change==='preempt')throw new Error('getter');
          Object.defineProperty(later,laterKey,{value:()=> 'new second'});
          return observer;
        }});
      }
      if(v.change==='data')obj[key]='replaced';
      if(v.change==='replace')Object.defineProperty(obj,key,{get(){trace.push(this===obj);return observer;}});
      if(v.change==='inherit'){delete obj[key];Object.setPrototypeOf(obj,{[key]:observer});}
      if(v.change==='not-callable')obj[key]='invalid';
      if(v.change==='getter-throws')Object.defineProperty(obj,key,{get(){trace.push(this===obj);throw new Error('getter');}});
    }
    let result;
    try{
      const r=exports[fn.name](...v.args);
      result=Object.keys(r).map(k=>[units(k),displayValue(r[k])]);
    }catch(e){result=e.message==='getter'?'getter':[e.name,units(e.message)];}
    out.push([row.path,fn.name,result,trace]);
  }
  return out;
}

const lit=s=>'&['+units(s).join(',')+']';
function changed(v){
  if(!v.change)return [];
  const {table,property}=v.field,key=lit(property);
  const lines=['let table = owner.C_'+table+'();'];
  if(v.change==='data')return [...lines,'table.set('+key+', text("replaced"));'];
  if(v.change==='not-callable')return [...lines,'table.set('+key+', text("invalid"));'];
  if(v.change!=='preempt')lines.push('let seen=trace.clone();','let original=table.clone();');
  if(v.change==='getter-throws')return [...lines,'table.define_getter('+key+', move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });'];
  if(v.change!=='preempt')lines.push('let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});');
  if(v.next){
    const nextKey=lit(v.next.property);
    lines.push('let later=owner.C_'+v.next.table+'();','let seen=trace.clone();',
      'later.define_getter('+nextKey+',move |_| {seen.borrow_mut().push(json!("next"));Ok(text("untouched"))});','let seen=trace.clone();');
    const action=v.change==='preempt'?'Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_| Ok(WireText(vec![])))))':
      'later.set('+nextKey+',Value::Formatter(Formatter::new(|_,_|Ok(text("new second")))));Ok(Value::Formatter(callback.clone()))';
    lines.push('table.define_getter('+key+',move |_| { seen.borrow_mut().push(json!("first"));'+action+' });');
  }else if(v.change==='inherit')lines.push('table.delete('+key+');','table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));');
  else lines.push('let seen=trace.clone();','let original=table.clone();','table.define_getter('+key+', move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});');
  return lines;
}

export function nativeTextTableRustProbe(rows){
  const out=['use ported_runtime::native_text_tables::{Modules,support::*};','use ported_runtime::{public_types::MaybeMissing,wire::WireText};',
    'use std::{cell::RefCell,rc::Rc};','use serde_json::json;',
    'fn text(s:&str)->Value {Value::Text(WireText(s.encode_utf16().collect()))}',
    'fn main(){','let mut out=Vec::new();'];
  for(const row of rows)for(const fn of row.functions)for(const v of vectors(row,fn)){
    const ns='ported_runtime::native_text_tables::'+row.module;
    out.push('{','let realm=Modules::default();','let owner=realm.'+row.module+'();','let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));',...changed(v));
    const args=fn.params.map((p,i)=>{
      const s=v.args[i];
      if(p.keyType)return ns+'::T_'+p.keyType+'::ALL.iter().copied().find(|v|v.as_str()=='+rustString(s)+').expect("declared key")';
      return s===undefined?'None':p.optional?'Some('+lit(s)+')':lit(s);
    });
    const result=fn.importedType;
    out.push('let result=owner.f_'+fn.name+'('+args.join(',')+');','let normalized=match result {');
    if(result){
      const variant=result.type.replace(/^crate::/,'ported_runtime::')+'::'+result.variant;
      out.push('Ok('+variant+'(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},','Ok(_)=>panic!("unexpected value kind"),');
    }else out.push('Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},');
    out.push('Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};',
      'out.push(json!(['+rustString(row.path)+','+rustString(fn.name)+', normalized,*trace.borrow()]));','}');
  }
  out.push('serde_json::to_writer(std::io::stdout().lock(),&out).expect("write table comparison");','}','');
  return out.join('\n');
}
