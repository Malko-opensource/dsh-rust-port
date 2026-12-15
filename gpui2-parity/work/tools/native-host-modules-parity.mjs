import assert from 'node:assert/strict';
import {runInNewContext} from 'node:vm';
import ts from 'typescript';
import {units} from './language.mjs';
import {blob} from './native-host-types.mjs';

function tagged(v){
  if(v===undefined)return ['undefined'];if(v===null)return ['null'];
  if(typeof v==='number'){const b=Buffer.alloc(8);b.writeDoubleBE(v);return ['number',b.toString('hex')];}
  if(typeof v==='string')return ['text',units(v)];if(typeof v==='boolean')return ['bool',v];
  if(Array.isArray(v))return ['array',Array.from(v,tagged)];
  throw Error('Add an independent native comparator for '+typeof v);
}
function sample(f,st){
  const labels=new Set(['','other','\ud800']);
  function visit(n){if(ts.isCaseClause(n)&&ts.isStringLiteral(n.expression))labels.add(n.expression.text);ts.forEachChild(n,visit);}
  visit(st.body);
  let vectors=[[]];
  for(const param of f.parameters){
    let vals;
    if(param.rust==='bool')vals=[false,true];
    else if(param.rust==='f64')vals=[0,-0,NaN,Infinity,-Infinity,1.5];
    else if(param.rust.includes('crate::wire::WireText')){
      vals=[...labels];if(param.rust.startsWith('Option<'))vals.unshift(null);
      if(param.rust.startsWith('crate::public_types::MaybeUndefined<'))vals.unshift(undefined);
    }else throw Error('Add an original typed argument sample for '+param.rust);
    vectors=vectors.flatMap(v=>vals.map(a=>[...v,a]));
  }
  return vectors;
}
export function nativeHostReferenceCases(entries,read,inputs=[]){
  const snapshots=new Map(inputs.map(r=>[r.path,r]));
  const records=new Map(),functions=new Map();
  for(const r of entries){
    const raw=Buffer.from(read(r.source));assert.equal(blob(raw),r.gitBlob);
    const file=ts.createSourceFile(r.path,raw.toString(),ts.ScriptTarget.Latest,true);records.set(r.path,{r,file});
    for(const f of r.functions){
      const node=file.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text===f.name&&n.getStart()===f.range[0]&&n.end===f.range[1]);
      assert.ok(node,'original Host function missing '+r.path+' '+f.name);functions.set(r.path+'#'+f.name,{r,file,f,node});
    }
  }
  function evaluate(entry,seen=new Set()){
    const {r,f,file,node}=entry,id=r.path+'#'+f.name;assert.ok(!seen.has(id));const next=new Set(seen).add(id);
    const bindings=Object.create(null),decls=[];
    for(const item of r.initializers){
      const d=file.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations]).find(d=>
        d.getStart()===item.range[0]&&d.end===item.range[1]&&d.name.text===item.name);
      assert.ok(d);const calls=d.initializer.expression.expression.elements;
      assert.equal(calls.length,item.entries.length);
      calls.forEach((call,i)=>{
        const p=item.entries[i],fn=functions.get(p.origin+'#'+p.name);assert.ok(fn);
        const n=call.expression.text;
        const binding=file.statements.filter(ts.isImportDeclaration).flatMap(s=>s.importClause?.namedBindings?.elements??[]).find(b=>b.name.text===n);
        assert.equal((binding?.propertyName??binding?.name)?.text,p.name);
        bindings[n]=evaluate(fn,next);
      });
      decls.push('const '+d.getText()+';');
    }
    for(const d of f.dependencies){
      if(r.initializers.some(i=>i.name===d.name&&d.path===r.path))continue;
      if(d.primitiveIdentity){
        const r=snapshots.get(d.path);assert.ok(r);const bytes=Buffer.from(read(r.source));assert.equal(blob(bytes),d.sourceBlob);
        const owner=ts.createSourceFile(d.path,bytes.toString(),99,true),fn=owner.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text===d.name);
        assert.deepEqual([fn.getStart(owner),fn.end],d.range);
        const body=ts.transpileModule(fn.getText(owner).replace(/^export\s+/,''),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
        bindings[d.alias]=runInNewContext(body+'\n'+fn.name.text,Object.create(null),{timeout:2000});continue;
      }
      const target=functions.get(d.path+'#'+d.name);assert.ok(target,'add an independent oracle for '+d.path+'#'+d.name);
      const imports=file.statements.filter(ts.isImportDeclaration).flatMap(s=>s.importClause?.namedBindings?.elements??[]);
      const aliases=d.path===r.path?[d.name]:imports.filter(e=>(e.propertyName??e.name).text===d.name&&e.parent.parent.parent.moduleSpecifier.text===d.specifier).map(e=>e.name.text);
      assert.ok(aliases.length);for(const alias of aliases)bindings[alias]=evaluate(target,next);
    }
    decls.push('function '+node.name.text+'('+node.parameters.map(p=>p.getText()).join(',')+')'+node.body.getText());
    const js=ts.transpileModule(decls.join('\n'),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
    return runInNewContext(js+'\n'+node.name.text,bindings,{timeout:2000});
  }
  const result=[];
  for(const entry of functions.values()){
    const {r,f,node}=entry,original=evaluate(entry),independent=evaluate(entry);
    for(const args of sample(f,node)){
      const a=original(...args),b=original(...args),c=independent(...args);
      result.push({id:r.module+'::'+f.rustName,args:args.map(tagged),expected:tagged(a),
        repeat:Array.isArray(a)?a===b:null,independent:Array.isArray(a)?a===c:null});
    }
  }
  return result;
}

export function nativeHostProbe(entries){
  function decoder(type,v){
    if(type==='f64')return 'f64::from_bits(u64::from_str_radix('+v+'[1].as_str().unwrap(),16).unwrap())';
    if(type==='bool')return v+'[1].as_bool().unwrap()';
    if(type==='crate::wire::WireText')return 'text(&'+v+')';
    if(type.startsWith('Option<'))return 'if '+v+'[0]=="null" {None} else {Some('+decoder(type.slice(7,-1),v)+')}';
    if(type.startsWith('crate::public_types::MaybeUndefined<'))return 'if '+v+'[0]=="undefined" {MaybeUndefined::Undefined} else {MaybeUndefined::Value('+decoder(type.slice('crate::public_types::MaybeUndefined<'.length,-1),v)+')}';
    throw Error('Add a native probe decoder for '+type);
  }
  const arms=[];
  for(const r of entries)for(const f of r.functions){
    assert.match(r.module,/^port_[a-z0-9_]+$/);assert.match(f.rustName,/^f_[A-Za-z_][\w]*$/);
    const mod='owners::'+r.module,params=f.parameters.map((p,i)=>decoder(p.rust,'a['+i+']'));
    const call=realm=>mod+'::'+f.rustName+'('+(f.stateful?['&'+realm,...params]:params).join(', ')+')';
    let body=[];
    if(f.stateful)body.push('let first='+mod+'::Module::initialize();let next='+mod+'::Module::initialize();');
    body.push('let x='+call('first')+';');
    function resultCode(type,v){
      if(f.resultBrand&&f.result===type){
        if(f.resultBrand==='string')return 'json!(["text",('+v+').value().0])';
        if(f.resultBrand==='number')return 'json!(["number",format!("{:016x}",('+v+').value().to_bits())])';
      }
      if(type==='f64')return 'json!(["number",format!("{:016x}",('+v+').to_bits())])';
      if(type.startsWith('crate::contracts::'))return 'json!(["text",('+v+').as_str().encode_utf16().collect::<Vec<_>>()])';
      if(type==='crate::wire::WireText')return 'json!(["text",('+v+').0])';
      if(type==='bool')return 'json!(["bool",'+v+'])';
      const optional='crate::public_types::MaybeUndefined<',arr='crate::public_types::ReadonlyArray<';
      if(type.startsWith(optional))return 'match '+v+' {MaybeUndefined::Undefined=>json!(["undefined"]),MaybeUndefined::Value(v)=>'+resultCode(type.slice(optional.length,-1),'v')+'}';
      if(type.startsWith(arr))return 'json!(["array",('+v+').slots().into_iter().map(|slot| match slot {MaybeMissing::Missing=>panic!("unexpected hole in filtered array"),MaybeMissing::Present(v)=>'+resultCode(type.slice(arr.length,-1),'v')+'}).collect::<Vec<serde_json::Value>>()])';
      return '{ let _ = '+v+'; unknown_item() }';
    }
    body.push('assert_eq!(row["expected"],'+resultCode(f.result,'&x')+',"{id}");');
    if(f.result.startsWith('crate::public_types::ReadonlyArray<')){
      body.push('assert_eq!(x.same_array(&'+call('first')+'),row["repeat"].as_bool().unwrap());',
        'assert_eq!(x.same_array(&'+call('next')+'),row["independent"].as_bool().unwrap());');
    }
    arms.push(JSON.stringify(r.module+'::'+f.rustName)+' => { '+body.join('\n')+' }');
  }
  return 'use ported_runtime::{native_host_modules as owners,public_types::{MaybeUndefined,MaybeMissing},wire::WireText};\n'+
    'use std::io::{self,Read};use serde_json::{Value,json};\nfn unknown_item()->Value {panic!("add a comparator for the new source value")}\nfn text(v:&Value)->WireText { WireText(v[1].as_array().unwrap().iter().map(|x|u16::try_from(x.as_u64().unwrap()).unwrap()).collect()) }\n'+
    'fn main(){let mut input=String::new();io::stdin().read_to_string(&mut input).unwrap();let rows: Vec<Value>=serde_json::from_str(&input).unwrap();'+
    'for row in &rows {let a=&row["args"];let id=row["id"].as_str().unwrap();match id {\n'+arms.join(',\n')+',_=>panic!("missing typed Host dispatch {id}")}}}\n';
}
