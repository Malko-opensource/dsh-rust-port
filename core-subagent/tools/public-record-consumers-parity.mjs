// Compare each emitted pinned function to its original declaration plus the
// original local callees. Only the Windows integration harness invokes either.
import ts from 'typescript';
import {dataflowOriginals,dataflowCases,dataflowProbeSupport} from './public-record-dataflow-parity.mjs';
import {units} from './language.mjs';
import {referenceBytes} from './reference-values.mjs';

const rt=s=>s.replace('crate::','ported_runtime::');
function original(row){
  const f=ts.createSourceFile(row.path,referenceBytes(row).toString('utf8'),ts.ScriptTarget.Latest,true);
  const fx=row.functions.map(e=>{
    const fn=f.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text===e.name&&n.getStart()===e.start&&n.end===e.end);
    if(!fn)throw Error('Pinned consumer declaration differs: '+row.path+'#'+e.name);
    return fn.getText().replace(/^export\s+/,'');
  });
  const js=ts.transpileModule(fx.join('\n')+'\nexport {'+row.functions.map(f=>f.name).join(',')+'}',{compilerOptions:{
    module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;
  const result={};Function('exports',js)(result);return result;
}
function snap(v,seen=new Map()){
  if(typeof v==='string')return {text:units(v)};
  if(v===null||typeof v!=='object')return v;
  if(seen.has(v))return {ref:seen.get(v)};seen.set(v,seen.size);
  return Array.isArray(v)?{array:v.map(x=>snap(x,seen))}:{object:Object.keys(v).map(k=>[units(k),snap(v[k],seen)])};
}
function samples(fields){
  let rows=[{}];
  for(const f of fields){
    const values=f.domain??(f.rust==='bool'?[true,false]:f.optional?[undefined,'']:['id']);
    rows=rows.flatMap(row=>values.map(v=>v===undefined?{...row}:{...row,[f.name]:v}));
  }
  return rows;
}
function argCtor(record){
  const args=record.fields.map(f=>{
    const n='v['+JSON.stringify(f.name)+']',text=n+'.as_str().unwrap()',t=rt(f.rust);
    if(f.stringAccess==='as_str')return t+'::ALL.iter().copied().find(|s|s.as_str()=='+text+').unwrap()';
    if(f.stringAccess==='units')return t+'::from_units(&'+text+'.encode_utf16().collect::<Vec<_>>()).unwrap()';
    if(f.rust==='bool')return n+'.as_bool().unwrap()';
    if(f.optional&&f.rust==='super::MaybeMissing<crate::wire::WireText>')return n+'.as_str().map(|s|MaybeMissing::Present(wire(s))).unwrap_or(MaybeMissing::Missing)';
    if(t.startsWith('ported_runtime::brands::')||t==='ported_runtime::wire::WireText')return t+'::from(wire('+text+'))';
    throw Error('Uncovered native argument type '+f.rust);
  });return rt(record.rust)+'::new('+args.join(',')+')';
}
export function publicRecordParity(manifest,{observe=true}={}){
  const rows=manifest.publicConsumerModules;
  const inputs=[],expected=[],arms=[],types=new Map(manifest.publicTypeModules.flatMap(m=>m.types.filter(t=>t.fields).map(t=>[t.rust,t])));
  let index=0;const reference=dataflowOriginals(rows);
  for(const row of rows){
    const legacy=row.functions.filter(f=>!f.dataflow);
    const functions=observe&&legacy.length?original({...row,functions:legacy}):null;
    for(const f of row.functions){
      const direct='ported_runtime::public_record_consumers::'+row.module+'::'+f.symbol;
      if(f.dataflow){
        const added=dataflowCases(f,observe?reference(row.path,f.name):null,direct,manifest.publicTypeModules);
        inputs.push(...added.inputs.map(v=>[index,v,0]));expected.push(...added.expected.map(v=>[[],v]));
        arms.push(index+' => '+added.arm+',');index++;continue;
      }
      const hasCallback=['record-array-builder','record-flow-factory','literal-callback-factory'].includes(f.kind),arg=types.get(f.params[0]);
      const scenarios=arg?samples(arg.fields):f.kind==='literal-validator'?[...f.literals,'','other',null,0,{},[]]:[null];
      const cases=hasCallback?[0,1,3]:[0];
      for(const input of scenarios)for(const fail of cases){
        inputs.push([index,input,fail]);if(!observe)continue;
        const keys=[],shared={en:'shared'},marker=Object.freeze({fail});
        function cb(key){keys.push(key);if(keys.length===fail)throw marker;return shared;}
        let observation;try{
          const args=arg?[input]:f.kind==='literal-validator'?[input]:[];if(hasCallback)args.push(cb);
          observation={value:snap(functions[f.name](...args))};
        }catch(e){observation=e===marker?{callbackError:true}:{error:[e.name,e.message]};}
        expected.push([keys,observation]);
      }
      let code='';
      if(hasCallback){
        const args=(arg?'&'+argCtor(arg)+',':'')+'&mut callback';code='match '+direct+'('+args+'){Ok(q)=>json!({"value":snap(&q,&mut HashMap::new())}),Err(e)=>json!({"callbackError":Rc::ptr_eq(&e,&marker)})}';
      }else if(f.kind==='literal-validator'){
        const method=f.result.startsWith('crate::contracts::')?'u.as_str().encode_utf16().collect::<Vec<_>>()':'u.units()';
        code='match '+direct+'(v.as_str().map(wire).as_ref().map(|q|q.0.as_slice())){Ok(u)=>json!({"value":{"text":'+method+'}}),Err(e)=>json!({"error":[e.name,String::from_utf16(&e.message.0).unwrap()]})}';
      }else if(f.kind==='record-branch'&&f.result==='crate::wire::WireText'){
        code='json!({"value":{"text":'+direct+'(&'+argCtor(arg)+').0}})';
      }else throw Error('Missing published consumer parity case '+row.path+'#'+f.name);
      arms.push(index+' => '+code+',');index++;
    }
  }
  return {inputs,expected,functions:index,source:`
use ported_runtime::{data_values::{Value as D,Object},public_types::MaybeMissing,wire::WireText};
use std::{rc::Rc,cell::RefCell,collections::HashMap,io::Read};
use serde_json::{json,Value as J};
${dataflowProbeSupport}
fn wire(s:&str)->WireText{WireText(s.encode_utf16().collect())}
fn snap(v:&D,seen:&mut HashMap<(bool,usize),usize>)->J{
 let id=match v{D::Array(a)=>Some((true,Rc::as_ptr(a) as usize)),D::Object(o)=>Some((false,Rc::as_ptr(o) as usize)),_=>None};
 if let Some(id)=id{if let Some(k)=seen.get(&id){return json!({"ref":k})}seen.insert(id,seen.len());}
 match v{D::Null=>J::Null,D::Bool(b)=>json!(b),D::Number(n)=>json!(n),D::Text(s)=>json!({"text":s}),
 D::Array(a)=>json!({"array":a.borrow().iter().map(|x|snap(x,seen)).collect::<Vec<_>>()}),
 D::Object(o)=>{let inner=o.borrow();json!({"object":inner.own_keys().into_iter().map(|k|json!([k,snap(inner.get(k).unwrap(),seen)])).collect::<Vec<_>>()})}}
}
fn main(){
 let mut input=String::new();std::io::stdin().read_to_string(&mut input).unwrap();let cases:Vec<(usize,J,usize)>=serde_json::from_str(&input).unwrap();
 let mut result=Vec::new();for (index,v,fail) in cases {
 let marker=Rc::new(());let mut obj=Object::default();obj.set(wire("en").0,D::Text(wire("shared").0));let shared=D::Object(Rc::new(RefCell::new(obj)));let mut keys=Vec::new();
 let mut callback=|s:&[u16]|{keys.push(String::from_utf16(s).unwrap());if keys.len()==fail{Err(marker.clone())}else{Ok(shared.clone())}};
 let observation=match index{\n`+arms.join('\n')+`\n_=>unreachable!()};result.push(json!([keys,observation]));}
 println!("{}",serde_json::to_string(&result).unwrap());}
`};
}
