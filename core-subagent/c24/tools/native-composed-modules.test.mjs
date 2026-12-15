import test from 'node:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync,writeFileSync,mkdtempSync,mkdirSync,rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import ts from 'typescript';
import {nativeValueBodies} from './native-composed-modules.mjs';
import {predicateCandidates} from './native-predicates.mjs';

const sample=`
export function select(x:any){return x?.value ?? {label:'unknown'}}
export function normalized(x:unknown){return typeof x==='string' && x.length>0 ? x : undefined}
export function names(x:any){ if(x==null)return []; return [{key:x.name}, x.name] }
export function selected(x:any){return x?.ok && x.details}
export function flags(x:any){return {status:x?.enabled ? 'yes' : 'no', n:-0, absent:undefined}}
export function member(x:any){return x.a.b}
export function previous(x:any){return x?.text??null}
export function copy(x:any){return x}
const helper=3;
export function closed(x:any){return x ? helper : 7}
export function rest(x:any){return {...x}}
export function intrinsic(x:any){return x.toString??'unknown'}
export function magic(x:any){return {__proto__:x}}
export function holes(x:any){return [,,x]}
export function later(x:any){return x?.a.b}
`;
test('whole JSON-input selectors preserve JS branches, missing inputs and allocated-versus-borrowed data',()=>{
  const result=nativeValueBodies(new Map([['src.ts',sample]]),{occupied:new Map([['src.ts',new Set(['previous'])]])});
  const found=result.modules.get('src.ts');
  assert.deepEqual(found.functions.map(f=>f.name),['select','normalized','names','selected','flags','member']);
  assert.equal(result.coverage.duplicates,1);assert.equal(result.coverage.emitted,6);
  assert.match(found.rust,/let left = field\(value/);
  assert.match(found.rust,/if truthy\(left\).*required_field/s);
  assert.match(found.rust,/Number\(-0\.0\)/);
  assert.ok(found.functions.every(f=>f.domain.includes('after original module initialization')));
});

test('multiple original parameter positions retain missing, null and separate borrowed objects',()=>{
  const bytes=`
export function make(name:string, data:any, fallback?:any){
  if(data===null)return {name, original:fallback};
  return {name,items:[data?.value, fallback ?? null]};
}
export function aliases(x:any,y:any){const other=y;return [x,other];}
export function overwritten(x:any, y:any=sideEffect()){return [x,y]}
export function rest(...args:any[]){return [args]}
export function side(x:any,y:any){ external(x);return [x,y] }
`;
  const result=nativeValueBodies(new Map([['m.ts',bytes]]),{parameterList:true});
  const hit=result.modules.get('m.ts');
  assert.deepEqual(hit.functions.map(f=>f.name),['make','aliases']);
  assert.deepEqual(hit.functions[0].parameters.map(p=>p.name),['name','data','fallback']);
  assert.match(hit.rust,/args\.get\(2\)\.copied\(\)\.flatten\(\)/);
  assert.equal(result.coverage.emitted,2);
});

const units=s=>Array.from({length:s.length},(_,i)=>s.charCodeAt(i));
function canonical(v,original) {
  if(v===undefined)return ['undefined'];
  if(v===null)return ['null'];
  if(typeof v==='boolean')return ['boolean',v];
  if(typeof v==='string')return ['text',units(v)];
  if(typeof v==='number'){const bits=new DataView(new ArrayBuffer(8));bits.setFloat64(0,v);return ['number',bits.getBigUint64(0).toString(16).padStart(16,'0')];}
  if(Array.isArray(v))return [original.has(v)?'array':'new-array',v.map(e=>canonical(e,original))];
  return [original.has(v)?'object':'new-object',Object.entries(v).map(([k,x])=>[units(k),canonical(x,original)])];
}
function vectors(metadata){
  const values=new Set([undefined,'null','true','false','0','-0','1.125','1e400','""','"\\ud800"','"value"','[]','{}','[null]','[""]','{"__proto__":false}']);
  const samples=[undefined,null,false,true,0,1,'','text',[],[null],{},...metadata.literals];
  for(const v of samples){
    values.add(JSON.stringify(v));
    for(const k of metadata.fields){
      values.add(JSON.stringify({[k]:v}));
      const obj=Object.fromEntries(metadata.fields.map(x=>[x,v]));
      values.add(JSON.stringify(obj));
      for(const other of metadata.fields.filter(x=>x!==k)){
        values.add(JSON.stringify({[other]:{[k]:v}}));
        values.add(JSON.stringify({...obj,[other]:'sample'}));
      }
    }
  }
  return [...values];
}
const snapshot=`
use ported_runtime::wire::{JsonKind,WireText};
use ported_runtime::wire_json::{JsonRef,WireJson};
use ported_runtime::predicate_consumers::Projection;
use serde_json::{json,Value};
fn number(v:f64)->Value {json!(["number",format!("{:016x}",v.to_bits())])}
fn source(v:JsonRef<'_>)->Value{
    match v.kind(){
        JsonKind::Null=>json!(["null"]),JsonKind::Bool=>json!(["boolean",v.boolean().unwrap()]),
        JsonKind::Number=>number(v.number().unwrap()),JsonKind::Text=>json!(["text",v.text().unwrap().0]),
        JsonKind::Array=>json!(["array",v.items().unwrap().map(source).collect::<Vec<_>>()]),
        JsonKind::Object=>json!(["object",v.keys().unwrap().into_iter().map(|k|json!([k.0,source(v.field(&k.0).unwrap())])).collect::<Vec<_>>()]),
    }
}
fn render(v:Projection<'_>)->Value{
    match v{
        Projection::Undefined=>json!(["undefined"]),Projection::Null=>json!(["null"]),
        Projection::Bool(b)=>json!(["boolean",b]),Projection::Number(n)=>number(n),
        Projection::Text(s)=>json!(["text",s]),Projection::Borrowed(x)=>source(x),
        Projection::Array(xs)=>json!(["new-array",xs.into_iter().map(render).collect::<Vec<_>>()]),
        Projection::Object(xs)=>json!(["new-object",xs.into_iter().map(|(k,x)|json!([k.encode_utf16().collect::<Vec<_>>(),render(x)])).collect::<Vec<_>>()]),
    }
}
`;

test('Windows compares each emitted function against its pinned TypeScript declaration on tagged JSON and undefined',{
  skip:process.platform!=='win32', timeout:600000,
},()=>{
  const base=new URL('../',import.meta.url),runtime=fileURLToPath(new URL('runtime/',base));
  const manifest=JSON.parse(readFileSync(new URL('upstream/translated.json',base)));
  assert.ok(manifest.nativeValueModules.length && manifest.multiInputModules.length);
  const rows=[...manifest.nativeValueModules.map(row=>({...row,registry:'native_value_bodies'})),
    ...manifest.multiInputModules.map(row=>({...row,registry:'multi_input_projections'}))];
  const arms=[],cases=[],expected=[],owners=[];
  for(const row of rows){
    const bytes=readFileSync(new URL(row.source,base));
    assert.equal(createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex'),row.gitBlob);
    const file=ts.createSourceFile(row.path,bytes.toString(),ts.ScriptTarget.Latest,true);
    const functions=predicateCandidates(file);
    for(const f of row.functions){
      const idx=arms.length,{fn}=functions.find(c=>c.name===f.name&&c.fn.getStart(file)===f.start);
      const raw=fn.body.getText(file);
      const params=fn.parameters.map(p=>p.name.text);
      assert.deepEqual(params,f.parameters?.map(p=>p.name)??[f.param]);
      const js=ts.transpileModule('function original('+params.join(',')+') '+(ts.isBlock(fn.body)?raw:'{return ('+raw+');}'),
        {compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText;
      const invoke=new Function('"use strict";\n'+js+'\nreturn original;')();
      const multi=row.registry==='multi_input_projections';
      arms.push(idx+' => ported_runtime::'+row.registry+'::'+row.module+'::'+f.symbol+(multi?'(&args),':'(args.first().copied().flatten()),'));
      owners.push(row.path+'#'+f.name);
      const values=vectors(f);
      const samples=multi?[[],...values.map((text,i)=>params.map((_,j)=>j===0?text:values[(i+j*13)%values.length])),
        ...params.map((_,i)=>params.map((_,j)=>j===i?undefined:'{"value":3}'))]:values.map(v=>[v]);
      for(const texts of samples){
        const args=texts.map(t=>t===undefined?undefined:JSON.parse(t)),borrowed=new WeakSet();
        function mark(v){if(v&&typeof v==='object'){borrowed.add(v);for(const x of Object.values(v))mark(x);}}
        for(const input of args)mark(input);
        cases.push({idx,texts});
        try{expected.push(['ok',canonical(invoke(...args),borrowed)]);}
        catch(e){expected.push([e.name,e.message]);}
      }
    }
  }
  const dir=mkdtempSync(join(tmpdir(),'native-value-comparison-'));
  try{
    mkdirSync(join(dir,'src'));
    writeFileSync(join(dir,'Cargo.toml'),'[package]\nname="native-value-comparison"\nversion="0.0.0"\nedition="2021"\n'+
      '[dependencies]\nported-runtime={path='+JSON.stringify(runtime.replaceAll('\\','/'))+'}\nserde_json="1"\n');
    writeFileSync(join(dir,'src/main.rs'),snapshot+`
use std::io::{self,Read};
fn main(){
    let mut text=String::new();io::stdin().read_to_string(&mut text).unwrap();
    let cases:Vec<Value>=serde_json::from_str(&text).unwrap();
    let out:Vec<_>=cases.into_iter().map(|row|{
        let values:Vec<_>=row["texts"].as_array().unwrap().iter().map(|v|v.as_str().map(|raw|serde_json::from_str::<WireJson>(raw).unwrap())).collect();
        let args:Vec<_>=values.iter().map(|v|v.as_ref().map(WireJson::root)).collect();
        let result=match row["idx"].as_u64().unwrap(){${arms.join('\n')}_=>unreachable!()};
        match result{Ok(v)=>json!(["ok",render(v)]),Err(e)=>json!(["TypeError",e.to_string()])}
    }).collect();
    println!("{}",json!(out));
}`);
    const run=spawnSync('cargo',['run','--quiet','--offline'],{cwd:dir,input:JSON.stringify(cases),encoding:'utf8',
      maxBuffer:96*1024*1024,timeout:560000,env:{...process.env,CARGO_TARGET_DIR:process.env.CARGO_TARGET_DIR??join(runtime,'target')}});
    assert.equal(run.status,0,run.error?.message??run.stderr);const returned=JSON.parse(run.stdout);
    assert.equal(returned.length,expected.length);
    for(let i=0;i<cases.length;i++)assert.deepEqual(returned[i],expected[i],owners[cases[i].idx]+' '+JSON.stringify(cases[i].texts));
  }finally{rmSync(dir,{recursive:true,force:true});}
});
