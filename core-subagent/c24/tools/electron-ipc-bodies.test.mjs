import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import test from 'node:test';
import {runInNewContext} from 'node:vm';
import ts from 'typescript';
import {electronIpcBodies,electronIpcBodiesTarget} from './electron-ipc-bodies.mjs';
import {ipcWirePairs} from './electron-ipc-contracts.mjs';
import {referenceBytes} from './reference-values.mjs';

const root=fileURLToPath(new URL('../',import.meta.url));
const read=p=>readFileSync(join(root,p),'utf8');

function fixture(source,setup='') {
  const inputs=new Map([['a/ui.ts',"import {ipcRenderer} from 'electron';ipcRenderer.invoke('unlisted:sample',{});"],
    ['b/host.ts',"import {ipcMain as main} from 'electron'; "+setup+"\nmain.handle('unlisted:sample', (event,value,mode)=>{"+source+"});"]]);
  const {pairs}=ipcWirePairs(inputs);
  return electronIpcBodies(inputs,{pairs});
}

test('generates payload calculations and returned data from an unrelated channel, preserving original control-flow positions',()=>{
  const result=fixture(`
    authorize(event);
    if(typeof value!=='string'||!/^[A-Z]+$/.test(value))return {valid:false,code:4294967296};
    changeState();
    if(mode==='blocked')throw new Error('sample blocked');
    if(mode===null)return;
    if(typeof value!=='string'||value.length>6)throw new Error('long');
  `);
  assert.deepEqual(result.bodies.map(r=>[r.statement,r.terminal,r.narrowed]),[
    [1,'return-json','string'],[3,'throw',null],[4,'return-undefined',null],[5,'throw','string'],
  ]);
  assert.match(result.rust,/4294967296_i64/);
  assert.match(result.rust,/encode_utf16\(\)\.count\(\)/);
  assert.match(result.rust,/sample blocked/);
  assert.ok(result.bodies.every(r=>r.status==='generated-fragment'));
  assert.doesNotMatch(result.rust,/authorize\(event\)|changeState\(\)|tauri::command/);
});

test('leaves owner-dependent predicates, side effects, shadowed globals, dynamic messages and coercions in their owning source',()=>{
  for(const [stmt,declaration] of [
    ["if(event.senderFrame!==frame)throw new Error('foreign');",''],
    ["if(typeof value!=='string'||owners.has(value))throw new Error('bad');",''],
    ["if(test(value))return false;",''],
    ["if(typeof value!=='string')throw new Error(value);",''],
    ["if(mode===true)return sideEffect(value);",''],
    ["if(mode===true)throw new Error('bad');","const Error=customError;"],
    ["if(Array.isArray(value))return false;","const Array=customArray;"],
    ["if(/42/.test(value))return false;",''],
    ["if(value<42)return false;",''],
  ]){
    const result=fixture(stmt,declaration);
    assert.equal(result.bodies.length,0,stmt);
    assert.equal(result.diagnostics.length,1,stmt);
  }
  const stale=new Map([['x.ts',"import {ipcMain} from 'electron';ipcMain.handle('new',(_event,v)=>{if(v===null)return;});"]]);
  const start=stale.get('x.ts').indexOf('ipcMain.handle');
  assert.throws(()=>electronIpcBodies(stale,{pairs:[{channel:'old',handlers:[{path:'x.ts',start}]}]}),/identity changed/);
});

test('numeric projections preserve the native operand as a caller-supplied value',()=>{
  const source="const zoom=readNativeZoom(event); use(Math.round(value*zoom));";
  const result=fixture(source);
  assert.equal(result.bodies.length,1);
  const [op]=result.bodies;
  assert.equal(op.domain,'primitive-f64-operands-at-source-call');
  assert.deepEqual(op.arguments.map(a=>[a.kind,a.name]),[['payload','value'],['capture','zoom']]);
  assert.doesNotMatch(result.rust,/readNativeZoom/);
  assert.match(result.rust,/js_round\(\(value_0 \* value_1\)\)/);
  assert.equal(fixture(source,'const Math=otherMath;').bodies.length,0);
});

function bits(value) {
  if(Number.isNaN(value))return 'nan';
  const bytes=Buffer.alloc(8);bytes.writeDoubleBE(value);
  return bytes.toString('hex');
}
function readPinnedBodies() {
  const {bodies}=JSON.parse(read('upstream/translated.json')).ipcBodies;
  const pins=new Map(JSON.parse(read('inventory/all-files.json')).files.map(f=>[f.path,f.blob]));
  const sources=new Map();
  for(const {path} of bodies)if(!sources.has(path)){
    const text=referenceBytes({path,source:'upstream/adapters/'+path,gitBlob:pins.get(path)}).toString();
    sources.set(path,ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true));
  }
  return {bodies,sources};
}
function originalVectors(bodies,sources) {
  const fixture={};
  for(const row of bodies){
    const source=sources.get(row.path),parameters=row.arguments.map(v=>v.name);
    let snippet;
    function find(n){
      if(n.getStart(source)===row.start&&n.end===row.end&&
        (row.terminal==='numeric-normalization'?ts.isCallExpression(n):ts.isIfStatement(n)))snippet=n;
      else ts.forEachChild(n,find);
    }
    find(source);assert.ok(snippet,row.function);
    const body=snippet.getText(source),marker={},isNumber=row.terminal==='numeric-normalization';
    const js=ts.transpileModule('('+parameters.join(',')+') => {'+(isNumber?'return '+body:body+'; return fallthrough;')+'}',
      {compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None,moduleDetection:ts.ModuleDetectionKind.Legacy}}).outputText;
    const original=runInNewContext(js,{fallthrough:marker},{contextCodeGeneration:{strings:false,wasm:false}});
    const rows=[];fixture[row.function]=rows;
    if(isNumber){
      // JSON cannot encode NaN, infinities or signed zero; the fixture uses IEEE-754 bits.
      for(const x of [-Infinity,-2.5,-1.5,-0.5000000000000001,-0.5,-0.49,-0,0,0.49,0.5,1.5,2**52,Infinity,NaN])
        for(const scale of [-2,-1,0,0.5,1,2,Infinity]){
          const args=row.arguments.map(a=>a.kind==='capture'?scale:x);
          rows.push({args:args.map(v=>Number.isNaN(v)?'7ff8000000000000':bits(v)),expected:bits(original(...args))});
        }
      continue;
    }
    const strings=new Set(['',' ','!','~','~\n','\x7f','é','😀','ordinary']);
    function literals(n){if(ts.isStringLiteralLike(n)&&n.text.length<=64)strings.add(n.text);ts.forEachChild(n,literals);}
    literals(snippet.expression);
    const pool=[undefined,null,false,true,-1,0,0.5,1,128,1e20,[],{}, {button_name:'sign_in'},...strings];
    const variants=new Map();
    function add(values){
      const args={};row.arguments.forEach((a,i)=>{if(values[i]!==undefined)args[a.index]=values[i];});
      const key=JSON.stringify(args);if(variants.has(key))return;
      let expected;
      try {const result=original(...values);
        expected=result===marker?{continued:row.narrowed?values[0]:true}:result===undefined?{returnedUndefined:true}:{returned:result};}
      catch(error){assert.equal(error.name,'Error',row.function);expected={thrown:error.message};}
      variants.set(key,{args,expected});
    }
    // Exercise each input with every representative and every pair with a third
    // argument kept at neutral/numeric/string values, including all fixed enums.
    for(const base of [undefined,0,'application',...strings]){
      const values=row.arguments.map(()=>base);add(values);
      for(let i=0;i<values.length;i++)for(const x of pool){const v=[...values];v[i]=x;add(v);}
    }
    for(let i=0;i<parameters.length;i++)for(let j=i+1;j<parameters.length;j++){
      for(const x of pool)for(const y of pool){const v=parameters.map(()=>0);v[i]=x;v[j]=y;add(v);}
    }
    rows.push(...variants.values());
  }
  return fixture;
}

test('Windows compares compiled desktop Rust guard and normalization outputs against the pinned handler AST', {
  skip:process.platform!=='win32',
},()=>{
  const {bodies,sources}=readPinnedBodies(),fixture=originalVectors(bodies,sources);
  assert.ok(bodies.some(b=>b.status==='mounted-fragment'));
  assert.ok(bodies.some(b=>b.terminal==='return-json')&&bodies.some(b=>b.terminal==='numeric-normalization'));
  const dir=mkdtempSync(join(tmpdir(),'dsh-ipc-body-'));
  try{
    const file=join(dir,'vectors.json');writeFileSync(file,JSON.stringify(fixture));
    const r=spawnSync(process.env.CARGO??'cargo',['test','--locked','--manifest-path','desktop/Cargo.toml','--bin','ported-desktop',
      'electron_ipc_bodies::source_vectors::original_vectors','--','--exact'],{
      cwd:root,encoding:'utf8',windowsHide:true,env:{...process.env,DSH_IPC_BODY_VECTORS:file},maxBuffer:8*1024*1024,
    });
    assert.ifError(r.error);assert.equal(r.status,0,r.stdout+'\n'+r.stderr);assert.match(r.stdout,/test result: ok\. 1 passed/);
    assert.match(read(electronIpcBodiesTarget),/mod source_vectors/);
  }finally{rmSync(dir,{recursive:true,force:true});}
});
