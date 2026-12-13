import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdtemp,readFile,rm,writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {inspect} from 'node:util';
import {fileURLToPath,pathToFileURL} from 'node:url';
import ts from 'typescript';
import {backendDiagnosticSources} from './backend-diagnostic.mjs';

const root=fileURLToPath(new URL('../',import.meta.url));
const blobs=['9c7c4c1d0823d1a66c5c4722e1412829c023311b','e72533dae0e6dbe8a73a9c4936d4ec033016e45b',
  'c9fe7299351d7ac998bb8326643d911e5641dc12','ba2a3342f62c543297ca124283e02cfaaa6e43eb','3eac24036c0b14817a436011a1fa01b4ddf2af57'];
async function originals(dir) {
  const sources=[];
  for(const [i,path] of backendDiagnosticSources.slice(0,5).entries()){
    const bytes=await readFile(join(root,'upstream/adapters',path));
    assert.equal(createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex'),blobs[i],path);
    sources.push(bytes.toString('utf8'));
  }
  function declaration(source,name){
    const ast=ts.createSourceFile('d.ts',source,ts.ScriptTarget.Latest,true);
    const value=ast.statements.find(v=>ts.isClassDeclaration(v)&&v.name?.text===name);
    assert.ok(value?.members?.length,name);return value.getText(ast);
  }
  const emit=async(name,source)=>{
    const js=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText;
    await writeFile(join(dir,name+'.mjs'),js);
  };
  await emit('classes',declaration(sources[3],'StartupError')+'\n'+declaration(sources[4],'DesktopHostFatalError'));
  await emit('message',sources[0]);
  await emit('fatal',sources[1].replace("'@deepseek-ai/dsh-app-boot'","'./classes.mjs'"));
  await emit('composition',sources[2].replace("import { Context, type FiberState } from '@deepseek-ai/cordis'",
    "export const Context = { isolate: Symbol('isolate') }"));
  const library={};
  for(const file of ['classes','message','fatal','composition'])Object.assign(library,await import(pathToFileURL(join(dir,file+'.mjs')).href));
  return library;
}

function graph(values,root){
  const out=values.map(n=>{
    if(n.kind==='bigInt')return BigInt(n.value);if(n.kind==='symbol')return Symbol(n.description??undefined);
    if(n.kind==='array')return [];
    if(n.kind==='object')return {};
    if(n.kind==='error'){
      const e=n.class==='AggregateError'?new AggregateError([],n.message):new Error(n.message);
      if(n.name!==e.name)Object.defineProperty(e,'name',{value:n.name,writable:true,configurable:true});
      if(n.stack==null)delete e.stack;else e.stack=n.stack;
      return e;
    }
    if(n.kind==='undefined')return undefined;if(n.kind==='null')return null;return n.value;
  });
  for(const [i,n] of values.entries()){
    const value=out[i];
    if(n.items)value.push(...n.items.map(edge=>out[edge]));
    if(n.properties)for(const [key,edge] of n.properties)Object.defineProperty(value,key,{value:out[edge],enumerable:true,configurable:true});
    if(n.cause!=null)Object.defineProperty(value,'cause',{value:out[n.cause],configurable:true});
    if(n.errors!=null)Object.defineProperty(value,'errors',{value:out[n.errors],configurable:true});
  }
  return out[root];
}
const states=['pending','loading','active','failed','disposed','unloading'];
function composition(api,live){
  const symbols=new Map();
  const scope=n=>{if(n==null)return undefined;if(!symbols.has(n))symbols.set(n,Symbol(String(n)));return symbols.get(n);};
  const entries=live.entries.map(e=>({
    id:e.id,options:{name:e.module},parent:{tree:{ctx:{baseUrl:e.source??undefined}}},
    get disabled(){if(e.disabled==null)throw Error('observed expression failure');return e.disabled;},
    fiber:e.fiberState==null?undefined:{state:states.indexOf(e.fiberState),
      inject:Object.fromEntries(e.injections.map(i=>[i.name,true])),
      ctx:{[api.Context.isolate]:Object.fromEntries(e.injections.map(i=>[i.name,scope(i.scope)])),
        get(name){return e.injections.find(i=>i.name===name)?.available?true:undefined;}}},
  }));
  const store={};
  for(const r of live.registrations)store[scope(r.scope)]={name:r.service,ctx:{fiber:{state:states.indexOf(r.state),
    entry:r.entry==null?undefined:{id:r.entry}}}};
  return api.captureStartupComposition({loader:{entries:()=>entries},reflect:{store},
    get:()=>({packageOf:(name,source)=>{const e=live.entries.find(e=>e.module===name&&e.source===source);return e?.version?{version:e.version}:undefined;}})});
}
function sourceValue(api,c){
  if(c.kind==='json')return {v:c.raw,composition:null};
  if(c.kind==='graph')return {v:graph(c.values,c.root),composition:null};
  const entries=c.entries.map(({id,module,required,fiberState,outcome})=>({id,module,required,fiberState:fiberState??undefined,
    outcome:outcome.kind==='pending'?{kind:'pending',missing:outcome.missing}:{kind:'failed',error:graph(outcome.values,outcome.root),...(outcome.phase==null?{}:{phase:outcome.phase})}}));
  const snapshot=c.live==null?null:composition(api,c.live);
  const startup=new api.StartupError(c.message,entries);
  // Native constructors have no JS stack. Only stacks explicitly supplied by an observation are compared.
  delete startup.stack;if(startup.cause)delete startup.cause.stack;
  startup.composition=snapshot??undefined;
  if(c.path!=null)startup.startup={configurationPath:c.path,messages:[{ts:1,name:'test',type:'warn',args:['private logger arguments']}]};
  if(!c.wrap)return {v:startup,composition:snapshot};
  const v=new Error('Host startup failed',{cause:startup});delete v.stack;return {v,composition:snapshot};
}
function expected(api,c){
  const {v,composition}=sourceValue(api,c);
  let desktop=null,desktopError=null;
  try{desktop=api.desktopErrorState(v).message;}catch(e){desktopError=e.message;}
  const host=api.formatFatalDiagnostic(v);
  const options={depth:6,maxStringLength:64*1024,maxArrayLength:100,breakLength:120};
  let wrapped,wrapError=null;
  try{wrapped=new api.DesktopHostFatalError(v instanceof Error?v.message:String(v),host);delete wrapped.stack;}
  catch(e){wrapError=e.message;}
  return {desktop,desktopError,host,report:inspect(v,options),wrappedMessage:wrapped?api.desktopErrorState(wrapped).message:null,
    wrappedReport:wrapped?inspect(wrapped,options):null,privateDiagnostic:wrapped?.diagnostic??null,wrapError,composition};
}

test('Windows native diagnostic graph, startup snapshot and Host relay match pinned desktop implementations',{
  skip:process.platform!=='win32',
},async t=>{
  const dir=await mkdtemp(join(tmpdir(),'dsh-backend-diagnostic-'));t.after(()=>rm(dir,{recursive:true,force:true}));
  const api=await originals(dir);
  const err=(message,fields={})=>({kind:'error',class:'Error',name:'Error',message,stack:null,...fields});
  const cases=[];const add=(name,data)=>cases.push({name,data});
  for(const [name,raw] of Object.entries({null:null,number:3.5,bool:false,string:"\ud800'a",array:[1,null,[2,3],{}],
    keys:{4:'four',1:'one',name:'plain','a-b':true},columns:Array.from({length:52},(_,i)=>i),
    wrappedString:('a'.repeat(55)+'\n').repeat(3),unicode:['长','한','😀','ñ','文本','東京','말','다'],
    nested:{a:{b:{c:{d:{e:{f:{g:8}}}}}}}}))add(name,{kind:'json',raw});
  add('object with shadowed coercion method',{kind:'json',raw:{toString:'noncallable'}});
  add('arbitrary thrown bigint',{kind:'graph',root:0,values:[{kind:'bigInt',value:'-9007199254740994'}]});
  add('arbitrary thrown symbol',{kind:'graph',root:0,values:[{kind:'symbol',description:'status'}]});
  add('bigint and symbol values',{kind:'graph',root:0,values:[{kind:'array',items:[1,2]},{kind:'bigInt',value:'-9007199254740994'},{kind:'symbol',description:'status'}]});
  add('aggregate identity and real inspected stack',{kind:'graph',root:0,values:[
    err('multiple',{class:'AggregateError',name:'AggregateError',errors:1,cause:2}),
    {kind:'array',items:[2,3]},err('observed',{stack:new Error('observed').stack,properties:[['code',4]]}),
    {kind:'text',value:'detail'},{kind:'text',value:'EIO'}]});
  add('cyclic aggregate and cause',{kind:'graph',root:0,values:[
    err('cycle',{class:'AggregateError',name:'AggregateError',cause:0,errors:1}),{kind:'array',items:[0]}]});
  add('shared real stack suffix',{kind:'graph',root:0,values:[
    err('outer',{stack:['Error: outer','    at one','    at two','    at three','    at four','    at five'].join('\n'),cause:1}),
    err('inner',{stack:['Error: inner','    at two','    at three','    at four','    at five'].join('\n')})]});
  add('UTF-16 total budget',{kind:'graph',root:0,values:[err('😀'.repeat(65536))]});
  const row=(id,extra)=>({id,module:'./'+id+'.mjs',version:'1',source:'file:///profile/cordis.yml',disabled:false,fiberState:'active',injections:[],...extra});
  const live={entries:[row('provider',{}),row('disabled',{disabled:true}),row('pending',{fiberState:'pending',injections:[
    {name:'agents',available:false,scope:1},{name:'present',available:true,scope:3},{name:'missing',available:false,scope:null}]}),
    row('failed',{disabled:null}),row('noSource',{source:null,version:'private-metadata'})],
    registrations:[{service:'agents',scope:1,state:'active',entry:'provider'},{service:'agents',scope:2,state:'pending',entry:null}]};
  const startup={kind:'startup',message:'startup failed',path:'C:\\profiles\\cordis.yml',wrap:true,live,entries:[
    {id:'pending',module:'./pending.mjs',required:true,fiberState:null,outcome:{kind:'pending',missing:['agents','missing']}},
    {id:'failure',module:'./failure.mjs',required:false,fiberState:3,outcome:{kind:'failed',values:[err('actual import failure',{cause:1}),err('observed nested error')],root:0,phase:'import'}}]};
  add('observed composition, pending and failed entries',startup);
  add('startup metadata unavailable',{...startup,wrap:false,path:null,live:null});
  add('bounded original entries and omitted observations',{...startup,wrap:false,message:'failure-😀'.repeat(2000),
    entries:Array.from({length:150},()=>startup.entries[0]),
    live:{entries:[...Array.from({length:257},(_,i)=>row('inactive-'+i,{disabled:true,module:'long-'.repeat(80)+i})),
      row('waiting',{fiberState:'pending',injections:Array.from({length:258},(_,i)=>({name:'missing-'+i,available:false,scope:null}))})],registrations:[]}});
  const results=spawnSync('cargo',['run','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','backend_diagnostic_parity'],
    {cwd:root,input:JSON.stringify(cases.map(c=>c.data)),encoding:'utf8',maxBuffer:32<<20,windowsHide:true});
  if(results.error)throw results.error;assert.equal(results.status,0,[results.stderr,results.stdout].join('\n'));
  const observed=JSON.parse(results.stdout);assert.equal(observed.length,cases.length);
  for(const [i,{name,data}] of cases.entries())await t.test(name,()=>{
    const source=expected(api,data);assert.deepEqual(observed[i],source);
    if(data.kind==='startup'){assert.ok(!source.host.includes('private logger arguments'));assert.ok(source.host.length<=65536);}
    assert.ok(!source.wrappedReport?.includes('--- startup entries ---'));
  });
});
