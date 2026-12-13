import ts from 'typescript';
import {createContext,Script} from 'node:vm';
import {createHash} from 'node:crypto';
import {units} from './language.mjs';
import {rustString} from './contracts.mjs';
import {preloadChecker} from './electron-forwarding-shape.mjs';
import {compileRenderedText} from './node-core-rendered.mjs';
import {renderedCases,renderedExpected,renderedProbe} from './node-core-rendered-parity.mjs';
import {compileNodeBufferModule} from './node-core-buffers.mjs';
import {compileNodeHashModule} from './node-core-hashes.mjs';
import {frozenReference,frozenProbe} from './node-core-frozen-parity.mjs';
import {collectionReference,collectionProbe} from './node-core-collection-parity.mjs';
import {resourceReference,resourceProbe} from './node-core-resource-parity.mjs';
import {referenceBytes} from './reference-values.mjs';

const strings=['','abc',' \t\r\n','\ufeff\u00a0A\u2029','A\u0000B','\u0085 C \u0085','\ud800','\udc00','\ud800\udc00','한글😀','a'.repeat(55),'b'.repeat(56),'z'.repeat(64),'C:\\Work\\example'];
const bytes=[[],[0],[0,1,2,255],[0xed,0xa0,0x80],Array.from({length:64},(_,i)=>i),Array.from({length:65},(_,i)=>255-i)];
const numbers=[0,-0,1,-1,0.5,31,32,33,NaN,Infinity,-Infinity,2**53];
const cases={string:strings,number:numbers,bytes};
const codecStrings=['A','AB','AA','ABD','ABC','QQ==','Q=Q','=-_+/', 'Zm9vYmFy','QQ===ignored','a+/b-_c','a\u0100b','\ud83d\ude00QQ', 'Q\u0141Q', 'Q\udc3dQ','x\r\ny\t=tail'];
for(const digit of 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_')codecStrings.push('A'+digit,'AA'+digit,'AAA'+digit);
const codecBytes=[...bytes, ...Array.from({length:256},(_,v)=>[v]),Array.from({length:256},(_,v)=>v)];
function matrix(fn,codec){
  if(!fn.params.length)return [[]];
  if(codec){const domain=fn.params[0].type==='bytes'?codecBytes:[...strings,...codecStrings];return domain.map(x=>[x]);}
  return Array.from({length:Math.max(...fn.params.map(p=>cases[p.type].length))},(_,i)=>
    fn.params.map((p,j)=>cases[p.type][(i+3*j)%cases[p.type].length]));
}
function bits(v){const b=Buffer.alloc(8);b.writeDoubleBE(v);return b.toString('hex');}
const identifier=s=>/^[A-Za-z_][\w]*$/.test(s);
function sourceApi(row,read){
  const code=read(row).toString(),f=ts.createSourceFile(row.path,code,ts.ScriptTarget.Latest,true);
  const checker=preloadChecker(new Map([[row.path,f]]));
  const module=row.rendered?compileRenderedText(f,checker,row.rendered):(row.builtins?compileNodeBufferModule:compileNodeHashModule)(f,checker);
  if(!module||JSON.stringify(module.functions)!==JSON.stringify(row.functions)||JSON.stringify(module.constants)!==JSON.stringify(row.constants))throw Error('Node core ABI differs: '+row.path);
  const js=ts.transpileModule(code,{compilerOptions:{target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.CommonJS}}).outputText;
  const scope=createContext({exports:{},...(row.builtins?{Buffer}:{}),require:name=>{if(name!=='node:crypto')throw Error('Unproved Node builtin');return {createHash};}},
    {codeGeneration:{strings:false,wasm:false}});
  new Script(js,{filename:row.path}).runInContext(scope,{timeout:1000});
  return scope.exports;
}
function packed(type,v){
  if(type==='string'&&typeof v==='string')return units(v);
  if(type==='number'&&typeof v==='number')return Number.isNaN(v)?'nan':bits(v);
  if(type==='maybe-buffer'&&v===undefined)return null;
  if((type==='buffer'||type==='maybe-buffer')&&Buffer.isBuffer(v))return Array.from(v);
  throw Error('Node core unexpected JS result');
}
export function nodeCoreReference(rows,read=referenceBytes){
  const values=[];
  for(const row of rows){
    if(row.frozen){values.push(...frozenReference(row,read(row)));continue;}
    if(row.collections){values.push(...collectionReference(row,read(row)));continue;}
    if(row.resources){values.push(...resourceReference(row,read(row).toString()));continue;}
    const api=sourceApi(row,read);
    for(const c of row.constants)values.push([row.path,c.name,'const',packed(c.type,api[c.name])]);
    for(const fn of row.functions.filter(f=>f.exported)){
      if(row.rendered){for(const [i,args]of renderedCases(fn.params).entries())values.push([row.path,fn.name,i,renderedExpected(api[fn.name],args)]);continue;}
      for(const [i,args]of matrix(fn,!!row.builtins).entries()){
        const actual=api[fn.name](...fn.params.map((p,j)=>p.type==='bytes'?Uint8Array.from(args[j]):args[j]));
        values.push([row.path,fn.name,i,packed(fn.type,actual)]);
      }
    }
  }
  return values;
}
function rustArg(type,v){
  if(type==='number')return 'f64::from_bits(0x'+bits(v)+')';
  return '&['+(type==='string'?units(v):v).join(', ')+']';
}
export function nodeCoreProbe(rows){
  const renders=renderedProbe(rows);
  const resources=resourceProbe(rows);
  const code=['use serde_json::{json, Value};',...resources.defs,...renders.defs,'fn main(){','    let mut rows: Vec<Value> = Vec::new();'];
  function record(path,name,i,type,call){
    if(type==='number')call='{ let n: f64 = '+call+'; if n.is_nan() { String::from("nan") } else { format!("{:016x}", n.to_bits()) } }';
    code.push('    { let actual = '+call+'; rows.push(json!(['+rustString(path)+', '+rustString(name)+', '+i+', actual])); }');
  }
  for(const row of rows){
    if(!identifier(row.module))throw Error('Invalid native module id');
    if(row.frozen){code.push(...frozenProbe(row));continue;}
    if(row.collections){code.push(...collectionProbe(row));continue;}
    if(row.resources){code.push(...resources.calls.get(row.path));continue;}
    const owner='ported_runtime::node_core_modules::'+row.module+'::';
    for(const c of row.constants){if(!identifier(c.name))throw Error('Invalid native constant');record(row.path,c.name,'"const"',c.type,owner+'C_'+c.name);}
    for(const fn of row.functions.filter(f=>f.exported)){
      if(!identifier(fn.name))throw Error('Invalid native function');
      if(row.rendered){for(const [i,call]of renders.calls.get(row.path).entries())record(row.path,fn.name,i,fn.type,call);continue;}
      for(const [i,args]of matrix(fn,!!row.builtins).entries())record(row.path,fn.name,i,fn.type,owner+'f_'+fn.name+'('+args.map((v,j)=>rustArg(fn.params[j].type,v)).join(', ')+')');
    }
  }
  code.push('    serde_json::to_writer(std::io::stdout().lock(), &rows).expect("write Node core values");','}','');
  return code.join('\n');
}
