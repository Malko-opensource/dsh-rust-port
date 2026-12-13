import test from 'node:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {pathToFileURL,fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import ts from 'typescript';
import {linkedScalarCalls,linkedScalarSupport} from './linked-scalar-calls.mjs';
import {scalarFunctions} from './scalar-functions.mjs';
import {wireModuleId} from './wire-catalog.mjs';

const seed=[
  'export const token="x";',
  'export function joinText(left:string,right:string):string{return left+right}',
  'export function first(x:number,y:number):number{return x-y}',
  'export function valid(x:string):boolean{return x.length>0}',
].join('\n');
const caller=[
  'import {joinText as combine,first as diff,token} from "./seed.js";',
  'export function text(a:string,b:string):string{return combine(combine(a,token),b)}',
  'export function minus(a:number,b:number):number{return diff(diff(a,b),a)}',
  'export function vector(inputs:readonly string[],p:string):readonly string[]{return inputs.some(x=>x.includes(token))?inputs.map(x=>x.replaceAll(token,p)):[...inputs,p]}',
  'export function pairs(a:string,n:number):Array<string|number>{const v=combine(a,token);return [v,n,v]}',
].join('\n');
const blob=s=>{const b=Buffer.from(s);return createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');};
const row=(path,source)=>({path,gitBlob:blob(source),module:wireModuleId(path)});
function build(files,seedText=seed,extra={}){
  const text={'seed.ts':seedText,...files},sources=new Map(Object.entries(text));
  const model=scalarFunctions('seed.ts',seedText);
  const registries={scalarModules:[{...row('seed.ts',seedText),...model}],...extra};
  return {sources,model,...linkedScalarCalls(sources,registries)};
}

test('linked bodies use the generated owner, alias identity, JS string units, arithmetic and primitive vectors',()=>{
  const {modules,coverage}=build({'entry.ts':caller,'consumer.ts':'import {text as concat} from "./entry.js"; export function end(x:string):string{return concat(x,x)}'});
  const r=modules.get('entry.ts');
  assert.equal(r.whole,true);assert.equal(modules.get('consumer.ts').whole,true);
  assert.deepEqual(r.functions.map(f=>f.name),['text','minus','vector','pairs']);
  assert.match(r.code,/::f_joinText\(a0, a1\)/);
  assert.match(r.code,/Vec<super::LinkedPrimitive>/);
  assert.match(r.code,/\.iter\(\)\.any\(/);
  assert.match(modules.get('consumer.ts').code,/crate::linked_functions::port_entry_\w+::f_text/);
  assert.ok(coverage.functionCallSites>=6);assert.ok(coverage.constantReadSites>=4);
});

test('re-exports, namespaces, default forwarding and duplicate star paths resolve the same original lexical owner',()=>{
  const {modules}=build({
    'a.ts':'export {joinText as f,token as default} from "./seed.ts"',
    'b.ts':'export * from "./a.ts"; export {default} from "./a.ts"',
    'c.ts':'export * from "./a.ts";export * from "./b.ts"; export {default} from "./b.ts"',
    'through.ts':'import fallback,* as a from "./c.ts";export function value(s:string):string{return a["f"](s,fallback)}',
    'bad.ts':'export function f(x:string,y:string):string{return y}',
    'ambiguous.ts':'export * from "./a.ts";export * from "./bad.ts";',
    'use.ts':'import {f} from "./ambiguous.ts";export function ambiguous(x:string):string{return f(x,x)}',
    'effect.ts':'import "./setup.ts";import {valid} from "./seed.ts"; export function validText(x:string):boolean{return valid(x)}',
    'setup.ts':'runEffect();export {}',
  });
  assert.equal(modules.get('through.ts').functions[0].dependencies[0].path,'seed.ts');
  assert.equal(modules.get('through.ts').whole,false);
  assert.equal(modules.has('use.ts'),false);assert.equal(modules.get('effect.ts').whole,false);
});

test('lexical shadows, mutable owners, type surfaces, invalid graph edges and ESM cycles cannot certify whole modules',()=>{
  const {modules}=build({
    'nested.ts':[
      'import {valid,token} from "./seed.ts";',
      'function taken(valid:string):string{return valid+token}',
      'function shadow(valid:string):boolean{return valid("bad")}',
      'function shadowLocal(x:string):boolean{const valid=x;return valid(x)}',
      'function computed(x:string):number{return opaque(valid(x))}',
      'const a = (value:unknown)=>typeof value==="string" && valid(value)?value:undefined;',
      'function enclosing(undefined:string) {return (v:unknown)=>typeof v==="string" && valid(v)?v:undefined}',
      'export interface Extra {value:string}',
    ].join('\n'),
    'broken.ts':'import {missing,valid} from "./seed.ts";export function ok(x:string):boolean{return valid(x)}',
    'one.ts':'import "./two.ts";import {valid} from "./seed.ts";export function one(x:string):boolean{return valid(x)}',
    'two.ts':'import "./one.ts";import {valid} from "./seed.ts";export function two(x:string):boolean{return valid(x)}',
    'type-inline.ts':'import {type A} from "./opaque.ts";import {valid} from "./seed.ts";export function ok(x:string):boolean{return valid(x)}',
    'all-type.ts':'import type {A} from "./opaque.ts";import {valid} from "./seed.ts";export function ok(x:string):boolean{return valid(x)}',
    'unknown-receiver.ts':'import {valid} from "./seed.ts";export function r(input:string):boolean{return ({valid}).valid(input)}',
  });
  const r=modules.get('nested.ts');
  assert.deepEqual(r.functions.map(f=>f.name),['taken','a']);
  assert.deepEqual(r.functions[0].dependencies.map(d=>d.name),['token']);assert.equal(r.whole,false);
  for(const path of ['broken.ts','one.ts','two.ts','type-inline.ts'])assert.equal(modules.get(path).whole,false,path);
  assert.equal(modules.get('all-type.ts').whole,true);assert.equal(modules.has('unknown-receiver.ts'),false);
  const changed=build({'e.ts':'import {valid} from "./seed.ts";export function f(s:string):boolean{return valid(s)}'},seed+'\nvalid = other;');
  assert.equal(changed.modules.size,0);
  const publicType=build({'e.ts':'import {valid} from "./seed.ts";export function f(s:string):boolean{return valid(s)}'},seed+'\nexport type A = string;');
  assert.equal(publicType.modules.get('e.ts').whole,false);
});

test('package subpath runtime branches and the pinned TypeScript source mapping must agree',()=>{
  const path='workspace/p/src/seed.ts',entry='app/src/run.ts',model=scalarFunctions(path,seed);
  const sources=new Map([[path,seed],[entry,'import {valid as yes} from "p/util"; export function run(s:string):boolean{return yes(s)}']]);
  const registries={scalarModules:[{...row(path,seed),...model}]};
  const resolve=(exp,source)=>linkedScalarCalls(sources,registries,{packages:new Map([['p',{root:'workspace/p',exports:{'./util':exp}}]]),paths:{'p/util':[source]}}).modules;
  const exp={types:'./lib/types/seed.d.ts',import:'./lib/types/seed.js',default:'./lib/types/seed.js'};
  assert.equal(resolve(exp,path).get(entry).whole,true);
  assert.equal(resolve({...exp,require:'./special.cjs'},path).size,0);
  assert.equal(resolve(exp,'elsewhere/seed.ts').size,0);
  assert.equal(resolve({types:exp.types},path).size,0);
});

test('stale registry data is rejected; verified data module constants read the original declaration table',()=>{
  const text='export const mark="\\ud800";', path='data.ts';
  const inputs={'entry.ts':'import {mark} from "./data.ts";export function value():string{return mark}',[path]:text};
  const good={dataModules:[{...row(path,text),exports:['mark']}]};
  const {modules}=build(inputs,seed,good);
  assert.match(modules.get('entry.ts').code,/crate::data_modules::lookup\("data.ts"\)/);
  assert.match(modules.get('entry.ts').code,/D::Units/);
  assert.throws(()=>build({...inputs,[path]:text+' '},seed,good),/stale or invalid/);
});

test('Windows compares original imported JS calls, replacement tokens, lone UTF-16 surrogates and signed numbers against generated Rust',{
  skip:process.platform!=='win32',
},async()=>{
  const linkedSource=caller+'\nexport function envelope(input:any){return {marker:token,data:input.data}}'+
    '\nexport function dispatch(s:string,sink:(b:boolean)=>void){sink(s===token)}';
  const {modules,model}=build({'entry.ts':linkedSource}), dir=mkdtempSync(join(tmpdir(),'linked-scalars-'));
  const compare=modules.get('entry.ts').functions.find(f=>f.kind==='expression'&&f.owner==='dispatch').name;
  try{
    const src=join(dir,'src');mkdirSync(src);
    for(const [name,code]of [['seed',seed],['entry',linkedSource]]){
      writeFileSync(join(dir,name+'.js'),ts.transpileModule(code,{compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ESNext}}).outputText);
    }
    writeFileSync(join(dir,'package.json'),'{"type":"module"}');
    const reference=await import(pathToFileURL(join(dir,'entry.js')).href);
    const rows=[['','',[]],['\ud800','$$',['axx','x','']],['🦉',"$&$' $"+String.fromCharCode(96),['x-z']],['\udfff','\0',['none','here']]];
    const inputs=rows.map(([a,b,v],i)=>({a,b,v,i})),nums=[-0,1/0,0/0,-3.5],units=s=>Array.from({length:s.length},(_,i)=>s.charCodeAt(i));
    const numberResult=x=>Number.isNaN(x)?'NaN':Object.is(x,-0)?'-0':String(x);
    const projectionInputs=[undefined,'null','{}','{"data":"\\ud800"}'];
    const expected=inputs.map(({a,b,v,i})=>{
      const raw=projectionInputs[i];let out,comp;
      reference.dispatch(i===2?'x':a,value=>{comp=value;});
      try{const e=reference.envelope(raw===undefined?undefined:JSON.parse(raw));out=['ok',units(e.marker),e.data===undefined?null:units(e.data)];}
      catch(e){out=['error',e.message];}
      return [units(reference.text(a,b)),numberResult(reference.minus(nums[i],1)), reference.vector(v,b).map(units),
        reference.pairs(a,i).map(v=>typeof v==='number'?v:units(v)),comp,out];
    });
    const write=(group,path,code)=>{const d=join(src,group);mkdirSync(d,{recursive:true});writeFileSync(join(d,wireModuleId(path)+'.rs'),code);};
    write('scalar_functions','seed.ts',model.code);write('linked_functions','entry.ts',modules.get('entry.ts').code);
    writeFileSync(join(src,'scalar_functions','mod.rs'),'pub mod '+wireModuleId('seed.ts')+';');
    writeFileSync(join(src,'linked_functions','mod.rs'),linkedScalarSupport()+'pub mod '+wireModuleId('entry.ts')+';');
    const crate=fileURLToPath(new URL('../runtime',import.meta.url)).replaceAll('\\','/');
    writeFileSync(join(dir,'Cargo.toml'),'[package]\nname="linked_scalar_parity"\nversion="0.0.1"\nedition="2021"\n[dependencies]\nported-runtime={path='+JSON.stringify(crate)+'}\nserde_json="1"\n');
    writeFileSync(join(src,'main.rs'),[
      'pub use ported_runtime::{scalar_ops,scalar_pattern,wire,wire_json};mod scalar_functions;mod linked_functions;',
      'use linked_functions::'+wireModuleId('entry.ts')+'::*;use linked_functions::LinkedPrimitive as P;use serde_json::{Value,json};',
      'fn main(){let rows:Vec<(Vec<u16>,Vec<u16>,Vec<Vec<u16>>,usize,Option<String>)>=serde_json::from_reader(std::io::stdin().lock()).unwrap();',
      'let out:Vec<_>=rows.into_iter().map(|(a,b,v,i,raw)|{let n=f_minus([-0.0,f64::INFINITY,f64::NAN,-3.5][i],1.0);',
      'let repr=if n.is_nan(){String::from("NaN")}else if n==0.0 && n.is_sign_negative(){String::from("-0")}else{scalar_ops::number_text(n)};',
      'let packed:Vec<Value>=f_pairs(&a,i as f64).into_iter().map(|v|match v{P::Text(t)=>json!(t),P::Number(n)=>json!(n),P::Boolean(b)=>json!(b)}).collect();',
      'let input=raw.as_deref().map(|s|serde_json::from_str::<wire_json::WireJson>(s).unwrap());',
      'let out=match f_envelope(input.as_ref().map(wire_json::WireJson::root)){Err(e)=>json!(["error",e.to_string()]),Ok(linked_functions::LinkedProjection::Object(fields))=>{',
      'let marker=match &fields[0].1{linked_functions::LinkedProjection::Value(linked_functions::LinkedValue::Text(t))=>t,_=>panic!()};',
      'let data=match &fields[1].1{linked_functions::LinkedProjection::Input(v)=>v.and_then(wire_json::JsonRef::text).map(|t|&t.0),_=>panic!()};',
      'json!(["ok",marker,data])},Ok(_)=>panic!()};',
      'let sample=if i==2 {&[120u16][..]} else {a.as_slice()};',
      'json!([f_text(&a,&b),repr,f_vector(&v,&b),packed,f_'+compare+'(sample),out])}).collect();println!("{}",json!(out));}',
    ].join('\n'));
    const input=inputs.map(({a,b,v,i})=>[units(a),units(b),v.map(units),i,projectionInputs[i]??null]);
    const run=spawnSync('cargo',['run','--quiet','--offline'],{cwd:dir,input:JSON.stringify(input),encoding:'utf8',timeout:200000});
    assert.equal(run.status,0,run.error?.message??run.stderr);assert.deepEqual(JSON.parse(run.stdout),expected);
  }finally{rmSync(dir,{recursive:true,force:true});}
});


test('linked expressions retain original consumer spans, captures and declaration privacy',()=>{
  const source=`
    import {token,valid} from "./seed.ts";
    function work(input:string, opaque:(v:unknown)=>unknown) {
      opaque(input === token); opaque({tag:token, input}); opaque(input);
    }
    export function denial(record:unknown){ return {kind:token, payload:record} }
    export function shadow(){ consume(Math.floor(token.length)); const Math=globalThis.Math; }
  `;
  const {modules}=build({'body.ts':source});
  const m=modules.get('body.ts');
  assert.equal(m.whole,false);
  const [cmp,obj]=m.functions.filter(f=>f.kind==='expression'&&f.owner==='work');
  assert.equal(source.slice(cmp.start,cmp.end),'input === token');
  assert.deepEqual(cmp.captures.map(p=>[p.name,p.type]),[['input','string']]);
  assert.equal(source.slice(obj.start,obj.end),'{tag:token, input}');assert.equal(obj.type,'linked-value');
  const denial=m.functions.find(f=>f.name==='denial');assert.equal(denial.kind,'declaration');
  assert.equal(denial.type,'linked-json');assert.match(m.code,/LinkedProjection::Input\(p_record\)/);
  const math=m.functions.filter(f=>f.owner==='shadow');
  assert.ok(math.every(f=>!source.slice(f.start,f.end).includes('Math.floor')));
  const secret='const token="private"; export {token as other};';
  const p='owner.ts', raw='import {token} from "./owner.ts"; export function f(x:string){return x===token}';
  const denied=linkedScalarCalls(new Map([[p,secret],['use.ts',raw]]),{partialScalars:[{
    ...row(p,secret),exports:[{name:'token',local:'token',rust:'C_token',type:'string'}],
  }]});
  assert.equal(denied.modules.size,0);
});

test('verified Host ESM build maps are recorded only for used scalar imports, including barrel redirects',()=>{
  const lib='packages/group/lib', p=lib+'/src/index.ts', barrel='packages/group/reexport', imported=barrel+'/src/index.ts';
  const user='apps/good/src/index.ts', packageName='@fixture/lib', barrelName='@fixture/barrel';
  const config="import {defineConfig} from 'tsdown';export default defineConfig({entry:['lib/types/index.js'],outDir:'lib',format:['esm'],platform:'node',target:'es2024',fixedExtension:false,dts:false,clean:false})";
  const exp={types:'./lib/types/index.d.ts',default:'./lib/index.js'};
  const aliases={[packageName]:['./'+lib+'/src'],[barrelName]:['./'+barrel+'/src']};
  const inputs=new Map([['tsconfig.base.json',JSON.stringify({compilerOptions:{module:'esnext',declaration:true,paths:aliases}})]]);
  for(const [name,dir]of [[packageName,lib],[barrelName,barrel]]){
    inputs.set(dir+'/tsconfig.json',JSON.stringify({extends:'../../../tsconfig.base.json',compilerOptions:{rootDir:'src',outDir:'lib/types'},include:['src']}));
    inputs.set(dir+'/package.json',JSON.stringify({name,type:'module',exports:{'.':exp}}));inputs.set(dir+'/tsdown.config.ts',config);
  }
  const packages=new Map([[packageName,{root:lib,exports:{'.':exp}}],[barrelName,{root:barrel,exports:{'.':exp}}]]);
  const model=scalarFunctions(p,seed),registry={scalarModules:[{...row(p,seed),...model}]};
  const sources=new Map([[p,seed],[imported,'export {token as text} from "@fixture/lib";'],[user,'import {text} from "@fixture/barrel";export function yes(x:string){return x===text}']]);
  const run=()=>linkedScalarCalls(sources,registry,{packages,tracked:new Map([...inputs,...sources]),paths:aliases,buildInputs:inputs});
  const ok=run();
  assert.deepEqual(ok.buildEvidence.map(x=>x.specifier),[barrelName,packageName]);
  assert.deepEqual(ok.modules.get(user).functions[0].dependencies[0].buildSpecifiers,[barrelName,packageName]);
  inputs.set(lib+'/tsdown.config.ts',config.replace('lib/types/index.js','lib/types/other.js'));
  assert.equal(run().modules.size,0);
  inputs.set(lib+'/tsdown.config.ts',config);sources.set(lib+'/src.ts','export {};');
  assert.equal(run().modules.size,0);
});

test('source-local stable owners and parameter-only callback projections preserve the original binding and read order',()=>{
  const path='packages/session/example/src/rows.ts';
  const source=[
    'export const tag="fixed";',
    'function positive(n:number):boolean{return n>0}',
    'export function submit(n:number, publish:Function){publish({valid:positive(n),kind:tag})}',
    'export function pairs(items:Row[]){return items.map(row=>({first:row.a,second:row?.b,source:row}))}',
    'export function shadow(tag:string, sink:Function){sink(tag==="unrelated")}',
    'const external:any=load();',
    'export function unsafe(items:Row[]){return items.map(row=>({a:row.a,b:external.c}))}',
    'export function inherited(items:Row[]){return items.map(row=>({a:row.toString}))}',
    'export function defaulted(items:Row[]){return items.map((row=getRow())=>({a:row.a}))}',
  ].join('\n');
  const compiled=scalarFunctions(path,source),reg={scalarModules:[{...row(path,source),...compiled}]};
  const result=linkedScalarCalls(new Map([[path,source]]),reg);
  const module=result.modules.get(path);
  assert.equal(module.whole,false);
  const projection=module.functions.find(f=>f.kind==='callable');
  assert.equal(source.slice(projection.start,projection.end),'row=>({first:row.a,second:row?.b,source:row})');
  assert.deepEqual(projection.dependencies,[]);assert.deepEqual(projection.captures,[]);
  assert.match(module.code,/linked_property\(p_row,"a",false\)\?.*linked_property\(p_row,"b",true\)\?.*Input\(p_row\)/);
  const emitted=module.functions.find(f=>f.kind==='expression'&&f.owner==='submit');
  assert.deepEqual(emitted.dependencies.map(d=>[d.path,d.name]),[[path,'positive'],[path,'tag']]);
  assert.match(module.code,/crate::scalar_functions::\w+::f_positive\(a0\)/);
  assert.equal(module.functions.length,2);
  const aliasSource='const tag="local",alt="exported"; export {alt as tag}; export function consume(x:string,s:Function){s(tag===x)}';
  const aliasReg={partialScalars:[{...row(path,aliasSource),exports:[{name:'tag',local:'alt',rust:'C_tag',type:'string'}]}]};
  assert.equal(linkedScalarCalls(new Map([[path,aliasSource]]),aliasReg).modules.size,0);
});

test('anonymous JSON predicates at original call sites preserve narrowing, read errors, short circuiting and scope',()=>{
  const path='packages/session/example/src/predicates.ts';
  const source=[
    'export function inspect(rows: Row[], outside:string){',
    ' rows.filter(r=>r.kind==="ok" && r.detail?.id!==null);',
    ' rows.some(r=>typeof r==="string" && r.length>0);',
    ' rows.find(r=>r.kind===outside);',
    ' rows.find(r=>r.constructor==="own");',
    ' rows.some(async r=>r.kind==="ok");',
    ' function shadow(Array:Custom){rows.some(r=>Array.isArray(r))}',
    ' rows.find((r=getRow())=>r.kind==="ok");',
    ' return rows.every(r=>r.tag==null || r.tag==="ready");',
    '}',
  ].join('\n');
  const mod=linkedScalarCalls(new Map([[path,source]]),{}).modules.get(path);
  assert.equal(mod.whole,false);
  const predicates=mod.functions.filter(f=>f.type==='json-predicate');
  assert.deepEqual(predicates.map(f=>[f.owner,source.slice(f.start,f.end)]),[
    ['filter','r=>r.kind==="ok" && r.detail?.id!==null'],['some','r=>typeof r==="string" && r.length>0'],
    ['every','r=>r.tag==null || r.tag==="ready"'],
  ]);
  assert.ok(predicates.every(f=>!f.exported&&!f.captures.length&&!f.dependencies.length));
  assert.match(mod.code,/required_field\(value, "kind".*\)\?[^\n]*&&[^\n]*field\(required_field\(value, "detail".*"id"/);
  assert.match(mod.code,/kind_in\(value, 16\).*&&.*expect\("string guard"\)\.0\.len\(\)/);
  assert.match(mod.code,/Result<bool, PredicateError>/);
});

test('dense JSON array calls use the original callback and route an imported consumer through the same public body',()=>{
  const path='packages/session/example/src/array.ts',user='packages/session/example/src/caller.ts';
  const source=[
    'export function seen(rows: readonly Row[]){return rows.some(row=>row.type==="ok")}',
    'export function inspect(msg:Msg){ const a=msg.rows.filter(row=>row.tag==="ok");',
    ' const b=msg.rows.findLast(row=>row.tag==="ok"); const c=msg.rows.map(row=>row.tag==="ok");',
    ' return msg.rows.every(row=>row.tag==="ok") }',
    'export function rejected(x:Msg){return getter(x).find(row=>row.tag==="ok")}',
    'const modified=(msg:Msg)=>msg.rows?.find(row=>row.tag==="ok");',
  ].join('\n');
  const caller='import {seen as contains} from "./array.ts"; export function submit(x:Msg){log(contains(x.rows))}';
  const build=linkedScalarCalls(new Map([[path,source],[user,caller]]),{});
  const m=build.modules.get(path),other=build.modules.get(user);
  const arrays=m.functions.filter(f=>f.arrayCall);
  assert.deepEqual(arrays.map(f=>f.arrayCall.method),['some','filter','findLast','map','every']);
  assert.equal(arrays[0].name,'seen');assert.equal(arrays[0].kind,'declaration');assert.ok(arrays[0].exported);
  assert.equal(m.whole,false);
  for(const row of arrays){
    assert.ok(m.functions.find(f=>f.name===row.arrayCall.callback&&f.type==='json-predicate'));
    assert.ok(m.code.includes('f_'+row.arrayCall.callback+'(Some(item))?'));
  }
  assert.match(m.code,/for item in iterator\.rev\(\).*return Ok\(Some\(item\)\)/);
  assert.match(m.code,/required_field\(p_msg, "rows", &\[114, 111, 119, 115\]\)\?, "filter", "msg.rows.filter"/);
  const [call]=other.functions;
  assert.deepEqual(call.arrayConsumer,{argument:['x','rows'],path,name:'seen'});
  assert.deepEqual(call.dependencies.map(d=>[d.path,d.name]),[[path,'seen']]);
  assert.equal(caller.slice(call.start,call.end),'contains(x.rows)');
  assert.match(other.code,/::f_seen\(crate::native_predicates::required_field\(p_x, "rows",/);
});
