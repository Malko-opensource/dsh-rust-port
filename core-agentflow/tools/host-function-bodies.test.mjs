import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {basename,join,resolve} from 'node:path';
import test from 'node:test';
import {fileURLToPath} from 'node:url';
import ts from 'typescript';
import {hostFunctionBodies,verifyHostFunctionBodies} from './host-function-bodies.mjs';
import {hostFunctionProbe,hostFunctionReferenceCases} from './host-function-parity.mjs';
import {hostFunctionSamples} from './host-function-vectors.mjs';

const blob=b=>createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');
function fixture(source,already=[]) {
  const path='entry.ts',file=resolve(tmpdir(),'host-body-public-fixture.ts'),project='tsconfig.json',configBlob=blob(Buffer.from('{}'));
  const options={target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,types:[],strict:true,skipLibCheck:true,declaration:true,
    emitDeclarationOnly:true,noEmitOnError:true};
  const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);
  host.getSourceFile=(name,...options)=>name===file?ts.createSourceFile(name,source,ts.ScriptTarget.ES2022,true):read(name,...options);
  let declaration;
  const program=ts.createProgram([file],options,host),emitted=program.emit(undefined,(path,bytes)=>{if(path.endsWith('.d.ts'))declaration=bytes;});
  assert.equal(emitted.emitSkipped,false,emitted.diagnostics.map(d=>ts.flattenDiagnosticMessageText(d.messageText,'\n')).join('\n'));
  const raw=Buffer.from(source),sources=new Map([[path,raw]]),projects=[{path:project,gitBlob:configBlob}];
  const records=[{path,sourceBlob:blob(raw),declaration,project,configBlob}];
  const opts={occupied:new Map([[path,new Set(already)]])},build=(rows=records)=>hostFunctionBodies(sources,rows,sources,projects,opts);
  return {...build(),build,records,projects,sources};
}

const source=`
  interface Row { name:string; inner?:{text:string}; tags:readonly string[] }
  const suffix='!';
  export function select(r:Row|undefined, use=false) {
    const text=r?.inner?.text ?? 'none';
    if(use)return text+suffix;
    return text;
  }
  export function same(a:unknown,b:unknown){return a===b;}
  export function box(x:Row){return {x,again:x,name:x.name,spare:undefined};}
  export function slots(xs: readonly unknown[], search:unknown){return xs.includes(search);}
  export function scalar(a:number,b:number){return a<b ? a : b;}
  export function bound(xs:string){return xs.trim().slice(0,1);}
  export function occupied(x:number){return x;}
  export class Custom {get computed(){return 'getter';}}
  export function accessor(c:Custom){return c.computed;}
  export function uiOrigin(url:URL){return url.origin;}
  export function callable(x:{apply():string}){return x.apply();}
  export function external(s:string){return s.toUpperCase();}
  export function arraySlice(xs:number[]){return xs.slice(0,1);}
  export function typedIncludes(xs:Uint8Array,n:number){return xs.includes(n);}
  export function shadow(Boolean:(v:unknown)=>boolean,x:unknown){return Boolean(x);}
  export function overloaded(x:string):string;
  export function overloaded(x:number):number;
  export function overloaded(x:string|number){return x;}
`;

test('Host checker resolves full original public signatures, scopes and method/property declarations',()=>{
  const r=fixture(source,['occupied']),row=r.modules[0],functions=row.functions;
  assert.deepEqual(functions.map(f=>f.name),['select','same','box','slots','scalar','bound']);
  assert.equal(row.whole,false);
  assert.deepEqual(functions[0].parameters.map(p=>[p.rust,p.optional]),[['&Value',false],['&Value',true]]);
  assert.equal(functions[4].fullPrimitiveDomain,true);
  assert.match(r.files.get(row.target),/includes\(/);
  const verify=(rows=r.modules,files=r.files)=>verifyHostFunctionBodies(rows,r.records,r.projects,e=>r.sources.get(e.path),p=>files.get(p));
  assert.deepEqual(verify(),{bodies:6,sources:1});
  const files=new Map(r.files);files.set(row.target,'changed');
  assert.throws(()=>verify(r.modules,files),/Rust mismatch/);
  assert.throws(()=>verify([{...row,functions:[{...functions[0],resultType:'wrong'},...functions.slice(1)]}]),/proof mismatch/);
  assert.throws(()=>r.build([{...r.records[0],sourceBlob:'0'.repeat(40)}]),/Stale original/);
  assert.throws(()=>r.build([{...r.records[0],configBlob:'0'.repeat(40)}]),/Stale original/);
});

const row={name:'\ud800',inner:{text:'active'},tags:[]},cyclic={};cyclic.self=cyclic;
const fixtureCases={select:[[undefined,undefined],[row,true],[{name:'',tags:[]},false]],same:[[cyclic,cyclic],[{},{}],[NaN,NaN],[-0,0]],
  box:[[row]],slots:[[[,],undefined],[[NaN],NaN],[[object()],object()]],scalar:[[0,-0],[NaN,Infinity]],bound:[[' \ud800x ']]};
function object(){return {a:1};}

test('independent JS oracle captures own undefined, sparse arrays, UTF-16 units, numerical equality and object identity',()=>{
  const r=fixture(source,['occupied']),cases=hostFunctionReferenceCases(r.modules,x=>r.sources.get(x.path),(_m,f)=>fixtureCases[f.name]);
  assert.equal(cases.length,14);
  const box=cases.find(c=>c.selected.endsWith('::f_box'));
  assert.deepEqual(box.expected.ok.roots,[['@',0],['@',3],['@',4]]);
  const equal=cases.filter(c=>c.selected.endsWith('::f_same'));
  assert.deepEqual(equal.map(c=>c.expected.ok.roots.at(-1)),[['b',true],['b',false],['b',false],['b',true]]);
  assert.ok(cases.filter(c=>c.selected.endsWith('::f_slots')).slice(0,2).every(c=>c.expected.ok.roots.at(-1)[1]));
  assert.ok(!hostFunctionProbe(r.modules).includes('f_accessor'));
});

test('Windows compares every published Host body against its pinned original', {skip:process.platform!=='win32',timeout:600000},()=>{
  const root=fileURLToPath(new URL('../',import.meta.url)),runtime=join(root,'runtime');
  const {hostFunctionModules:rows}=JSON.parse(readFileSync(join(root,'upstream/translated.json')));
  assert.ok(rows.length);
  const cases=hostFunctionReferenceCases(rows,r=>readFileSync(join(root,r.source)),hostFunctionSamples);
  const dir=mkdtempSync(join(tmpdir(),'host-function-comparison-'));
  try{
    mkdirSync(join(dir,'src'));
    writeFileSync(join(dir,'Cargo.toml'),'[package]\nname="host-function-comparison"\nversion="0.0.0"\nedition="2021"\n'+
      '[dependencies]\nserde_json="1"\nported-runtime={path='+JSON.stringify(runtime.replaceAll('\\','/'))+'}\n');
    const native=(filename,probe,cases)=>{
      writeFileSync(join(dir,'src/bin',filename+'.rs'),probe);
      const run=spawnSync('cargo',['run','--bin',filename,'--offline','--quiet'],{cwd:dir,input:JSON.stringify(cases),encoding:'utf8',timeout:570000,
        maxBuffer:16*1024*1024,env:{...process.env,CARGO_TARGET_DIR:process.env.CARGO_TARGET_DIR??join(runtime,'target')}});
      assert.equal(run.status,0,run.error?.message??run.stderr);
    };
    mkdirSync(join(dir,'src/bin'));native('published',hostFunctionProbe(rows),cases);
    const f=fixture(source,['occupied']);
    mkdirSync(join(dir,'src/bin/fixture_owners'));
    for(const [path,code]of f.files)writeFileSync(join(dir,'src/bin/fixture_owners',basename(path)),code);
    native('fixture','pub use ported_runtime::{public_types,wire,scalar_ops};\nmod fixture_owners;\n'+
      hostFunctionProbe(f.modules,{modulePath:'crate::fixture_owners'}),
      hostFunctionReferenceCases(f.modules,r=>f.sources.get(r.path),(_r,fn)=>fixtureCases[fn.name]));
  }finally{rmSync(dir,{recursive:true,force:true});}
});
