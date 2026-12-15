import ts from 'typescript';
import {Script,createContext} from 'node:vm';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {isDeepStrictEqual} from 'node:util';
import {rustString} from './contracts.mjs';
import {units} from './language.mjs';
import {referenceBytes} from './reference-values.mjs';
import {wireModuleId} from './wire-catalog.mjs';
import {nativeByteGuards} from './native-byte-guards.mjs';

function pcm(size=48){
  const b=Buffer.alloc(size);b.write('RIFF');b.writeUInt32LE(size-8,4);b.write('WAVEfmt ',8);b.writeUInt32LE(16,16);
  for(const [offset,value] of [[20,1],[22,1],[32,2],[34,16]])b.writeUInt16LE(value,offset);
  b.writeUInt32LE(16000,24);b.writeUInt32LE(32000,28);b.write('data',36);b.writeUInt32LE(size-44,40);return b;
}
function inputCases(fn){
  const cases=[],lang=fn.params.some(p=>p.type==='text');
  const add=(bytes,n=Number.POSITIVE_INFINITY,text='auto')=>cases.push({bytes:[...bytes],n,text});
  for(const len of [0,1,3,4,19,20,21,37,43,44,45,46,47,48,49,128])add(len<44?pcm().subarray(0,len):pcm(len));
  for(let offset=0;offset<44;offset++){const b=pcm();b[offset]^=128;add(b);}
  for(const n of [NaN,Infinity,-Infinity,-0,-1,0,1/32000,2/32000,4/32000,47,48])add(pcm(),n);
  if(lang)for(const text of ['', 'zh','en','yue','ja','ko','AUTO','\ud800','auto\0','auto ']){add(pcm(),48,text);add([],0,text);}
  return cases;
}
function bits(n){const b=Buffer.alloc(8);b.writeDoubleBE(n);return b.toString('hex');}
function snap(e){return {class:e.constructor.name,name:units(e.name),message:units(e.message),cause:Object.hasOwn(e,'cause')?snap(e.cause):null};}
export function byteGuardReference(rows,read=referenceBytes){
  const table=new Map(rows.map(r=>[r.path,r])),loaded=new Map();
  function load(r){
    if(loaded.has(r.path))return loaded.get(r.path);
    const source=read(r).toString(),js=ts.transpileModule(source,{fileName:r.path,compilerOptions:{target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.CommonJS}}).outputText;
    const scope=createContext({exports:{},Buffer,require:spec=>{const e=r.dependencies.find(e=>e.specifier===spec);if(!e||!table.has(e.path))throw Error('Unproved byte guard dependency');return load(table.get(e.path));}},{codeGeneration:{strings:false,wasm:false}});
    new Script(js,{filename:r.path}).runInContext(scope,{timeout:1000});loaded.set(r.path,scope.exports);return scope.exports;
  }
  const out=[];
  for(const r of rows){
    const api=load(r);
    for(const c of r.consumers){
      const fn=r.functions.find(f=>f.name===c.export);
      for(const [i,{bytes,n,text}]of inputCases(fn).entries()){
        const storage=Uint8Array.from([99,98,97,...bytes,96,95]);
        const value=storage.subarray(3,storage.length-2);
        let observed;try{observed=bits(api[fn.name](...fn.params.map(p=>p.type==='bytes'?value:p.type==='text'?text:n)));}
        catch(e){observed=snap(e);}
        out.push([r.path,c.symbol,i,observed]);
      }
    }
  }
  return out;
}
export function byteGuardProbe(rows){
  const code=['use serde_json::{json,Value};','use ported_runtime::error_classes::{ErrorModuleBindings,NativeError};',
    'use ported_runtime::byte_guards::SliceInput;','fn snapshot(e:&NativeError)->Value {',
    '    json!({"class":e.constructor().unwrap().descriptor().name(),"name":e.name().0,"message":e.message.0,',
    '        "cause":e.cause.as_ref().map(|c|snapshot(c.downcast_ref::<NativeError>().unwrap()))})','}',
    'fn main(){ let mut realm=ErrorModuleBindings::default(); let mut out=Vec::<Value>::new();'];
  for(const r of rows)for(const c of r.consumers){
    if(!/^call_\d+_\d+$/.test(c.symbol)||r.module!==wireModuleId(r.path))throw Error('Invalid byte guard probe target');
    const fn=r.functions.find(f=>f.name===c.export);
    for(const [i,{bytes,n,text}]of inputCases(fn).entries()){
      const args=fn.params.map(p=>p.type==='bytes'?'&input':p.type==='text'?'&['+units(text).join(',')+']':'f64::from_bits(0x'+bits(n)+')');
      code.push('{let backing:&[u8]=&[99,98,97,'+bytes.map(b=>b+',').join('')+'96,95];let input=SliceInput(&backing[3..backing.len()-2]);',
        'let got=ported_runtime::byte_guards::'+r.module+'::'+c.symbol+'(&mut realm,'+args.join(',')+');',
        'let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};',
        'out.push(json!(['+rustString(r.path)+','+rustString(c.symbol)+','+i+',value]));}');
    }
  }
  code.push('serde_json::to_writer(std::io::stdout().lock(),&out).unwrap();','}','');return code.join('\n');
}
export function verifyByteGuardModules(root,manifest,host,tracked){
  const entries=manifest.byteGuardModules,inputs=new Map(manifest.byteGuardInputs.map(r=>{
    if(tracked.get(r.path)?.blob!==r.gitBlob)throw Error('Changed byte guard input: '+r.path);return [r.path,referenceBytes(r)];
  }));
  const sources=new Map([...inputs].filter(([p])=>p.endsWith('.ts'))),rebuilt=nativeByteGuards(sources,{eligible:sources,candidates:new Set(entries.map(r=>r.path)),
    tracked,buildInputs:inputs,hostDeclarations:host.declarations,errorModules:manifest.errorModules,initializerModules:manifest.initializerModules});
  if(!isDeepStrictEqual([...inputs.keys()],rebuilt.inputs)||rebuilt.modules.size!==entries.length)throw Error('Byte guard graph differs');
  for(const r of entries){
    const calculated=rebuilt.modules.get(r.path);
    if(!calculated||r.module!==wireModuleId(r.path)||r.gitBlob!==tracked.get(r.path).blob||r.target!=='runtime/src/byte_guards/'+r.module+'.rs')throw Error('Byte guard owner differs: '+r.path);
    const {rust,...fields}=calculated;
    if(Object.keys(fields).some(k=>!isDeepStrictEqual(fields[k],r[k]))||readFileSync(join(root,r.target),'utf8')!==rust)throw Error('Byte guard target differs: '+r.path);
  }
  const index=rebuilt.support+'\n'+entries.map(r=>'pub mod '+r.module+';').join('\n')+'\n';
  if(index!==readFileSync(join(root,'runtime/src/byte_guards/mod.rs'),'utf8')||
    byteGuardProbe(entries)!==readFileSync(join(root,'runtime/examples/byte_guards.rs'),'utf8'))throw Error('Byte guard registry or probe differs');
  return rebuilt.coverage;
}
