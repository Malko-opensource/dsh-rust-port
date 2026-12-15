import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import test from 'node:test';
import ts from 'typescript';
import {blob} from './native-host-types.mjs';
import {nativeHostModules} from './native-host-modules.mjs';
import {verifyNativeHostModules} from './native-host-modules-proof.mjs';
import {nativeHostProbe,nativeHostReferenceCases} from './native-host-modules-parity.mjs';
import {wireModuleId} from './wire-catalog.mjs';

function fixture(mutated='',extra={},brandNames=[]){
  const raw={
    'types.ts':"export type Tone='warm'|'cool';",
    'owner.ts':`import type {Tone} from './types.ts';
      export function first():Tone|undefined{return 'warm'}
      export function empty():Tone|undefined{return undefined}
      export function unrecognized(s:string){return s.toUpperCase()}
      export function grade(value:string|null):Tone {switch(value){case null:case 'Warm':return 'warm';default:return 'cool'}}
      ${mutated}`,
    'input.ts':`import {first as read,empty,grade} from './owner.ts';import type {Tone} from './types.ts';
      const tones: readonly Tone[]=[read(),empty()].filter((t):t is Tone=>t!==undefined);
      export function list():readonly Tone[]{return tones}
      export function forward(s:string|null):Tone{return grade(s)}`,
    'closed.ts':"import type {Tone} from './types.ts'; export function grade(value:string|null):Tone {switch(value){case null:return 'warm';default:return 'cool'}}",
    ...extra,
    'effects.ts':"import './owner.ts'; export function label(value:string){return 'ok:'+value}",
  };
  const dir=mkdtempSync(join(tmpdir(),'typed-host-build-')),project='tsconfig.json',configBlob=blob(Buffer.from('{}'));
  const files=new Map(Object.entries(raw).map(([path,s])=>[path,Buffer.from(s)])),declarations=[],projects=[{path:project,gitBlob:configBlob}];
  try{
    for(const [path,value]of files)writeFileSync(join(dir,path),value);
    const options={strict:true,skipLibCheck:true,target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,
      types:[],allowImportingTsExtensions:true,declaration:true,emitDeclarationOnly:true,noEmitOnError:true};
    const p=ts.createProgram([...files.keys()].map(k=>resolve(dir,k)),options);
    const emitted=p.emit(undefined,(name,declaration,_bom,_errors,originals)=>{
      assert.equal(originals.length,1);const path=originals[0].fileName.split(/[\\/]/).at(-1);
      declarations.push({path,declaration,project,configBlob,sourceBlob:blob(files.get(path))});
    });
    assert.equal(emitted.emitSkipped,false,emitted.diagnostics.map(d=>ts.flattenDiagnosticMessageText(d.messageText,'\n')).join('\n'));
  }finally{rmSync(dir,{force:true,recursive:true});}
  const path='types.ts',nativeContracts=[{path,module:wireModuleId(path),gitBlob:blob(files.get(path)),types:['Tone']}];
  const branded=brandNames.map(([path,n,primitive])=>({path,module:wireModuleId(path),gitBlob:blob(files.get(path)),types:[{name:n,primitive}],functions:[]}));
  const generated=nativeHostModules(files,{nativeContracts,branded},{hostDeclarations:declarations,projects});
  const entries=[...generated.modules].map(([path,{rust,...r}])=>({path,source:path,...r}));
  const inputs=[...new Set(entries.flatMap(r=>r.inputs))].map(path=>({path,source:path,gitBlob:blob(files.get(path))}));
  const manifest={nativeContracts,branded,nativeHostEntries:entries,nativeHostInputs:inputs},read=k=>files.get(k)??generated.files.get(k);
  return {generated,entries,manifest,declarations,projects,read};
}

test('typed callable uses the original return union and preserves initialization, named owner and incomplete dependencies',()=>{
  const f=fixture(),map=f.generated.modules,owner=map.get('owner.ts'),consumer=map.get('input.ts');
  assert.equal(map.get('closed.ts').whole,true);assert.equal(owner.whole,false);assert.equal(consumer.whole,false);assert.equal(map.get('effects.ts').whole,false);
  assert.deepEqual(consumer.initializers[0].entries.map(e=>[e.origin,e.name]),[['owner.ts','first'],['owner.ts','empty']]);
  assert.equal(consumer.functions.find(f=>f.name==='list').stateful,true);
  assert.equal(consumer.functions.find(f=>f.name==='forward').dependencies[0].name,'grade');
  assert.match(consumer.rust,/impl Module .*initialize/);
  const cases=nativeHostReferenceCases(f.entries,f.read),lists=cases.filter(c=>c.id.endsWith('::f_list'));
  assert.equal(lists.length,1);assert.deepEqual(lists[0].expected,['array',[['text',[119,97,114,109]]]]);
  assert.equal(lists[0].repeat,true);assert.equal(lists[0].independent,false);
  assert.deepEqual(verifyNativeHostModules(f.manifest,f.declarations,f.projects,f.read),Object.fromEntries(Object.entries(f.generated.coverage).filter(([key])=>key!=='candidates')));
  assert.throws(()=>verifyNativeHostModules(f.manifest,f.declarations,f.projects,k=>k===owner.target?'changed':f.read(k)),/Rust mismatch/);
  assert.throws(()=>verifyNativeHostModules(f.manifest,f.declarations,f.projects,k=>k==='input.ts'?'changed':f.read(k)),/snapshot mismatch/);
});

test('a reassigned import provider cannot initialize data or certify its consuming module',()=>{
  const f=fixture('// @ts-expect-error JavaScript can rebind an exported declaration.\nfirst = () => undefined;'),consumer=f.generated.modules.get('input.ts');
  assert.ok(consumer);assert.deepEqual(consumer.initializers,[]);assert.equal(consumer.whole,false);
  assert.deepEqual(consumer.functions.map(f=>f.name),['forward']);
});

test('Windows checks every native Host entry against the original function and module state', {skip:process.platform!=='win32',timeout:600000},()=>{
  const root=fileURLToPath(new URL('../',import.meta.url)),runtime=join(root,'runtime'),read=p=>readFileSync(join(root,p));
  const {nativeHostEntries:entries,nativeHostInputs:inputs}=JSON.parse(read('upstream/translated.json'));assert.ok(entries.length);
  const cases=nativeHostReferenceCases(entries,read,inputs),dir=mkdtempSync(join(tmpdir(),'native-host-module-comparison-'));
  try{
    mkdirSync(join(dir,'src'));writeFileSync(join(dir,'src/main.rs'),nativeHostProbe(entries));
    writeFileSync(join(dir,'Cargo.toml'),'[package]\nname="native-host-module-comparison"\nversion="0.0.0"\nedition="2021"\n'+
      '[dependencies]\nserde_json="1"\nported-runtime={path='+JSON.stringify(runtime.replaceAll('\\','/'))+'}\n');
    const run=spawnSync('cargo',['run','--quiet','--offline'],{cwd:dir,input:JSON.stringify(cases),encoding:'utf8',timeout:560000,
      maxBuffer:16*1024*1024,env:{...process.env,CARGO_TARGET_DIR:process.env.CARGO_TARGET_DIR??join(runtime,'target')}});
    assert.equal(run.status,0,run.error?.message??run.stderr);
  }finally{rmSync(dir,{force:true,recursive:true});}
});

test('nominal primitive calls require original typed helper, live alias and matching brand',()=>{
  const core="declare const TAG:unique symbol;export type Tag<L extends string>=string & {readonly [TAG]:L};export function mark<T extends Tag<string>>(v:string|T):T{return v as T}";
  const raw={'id.ts':core,'barrel.ts':"export {mark as encode} from './id.ts';",
    'label.ts':"import type {Tag} from './id.ts';export type Label=Tag<'label'>;",
    'consumer.ts':"import {encode as call} from './barrel.ts';import type {Label} from './label.ts';export function make(a:string,b:string):Label{return call<Label>(`${a}|${b}`)}",
    'shadow.ts':"import {mark} from './id.ts';import type {Label} from './label.ts';export function shadow(mark:(s:string)=>Label):Label{return mark('text')}"};
  const f=fixture('',raw,[['label.ts','Label','String']]),row=f.generated.modules.get('consumer.ts');
  assert.ok(row);assert.match(row.rust,/crate::brand::brand_string/);assert.deepEqual(row.functions[0].dependencies[0].trail,['barrel.ts','consumer.ts']);
  assert.ok(!f.generated.modules.has('shadow.ts'));verifyNativeHostModules(f.manifest,f.declarations,f.projects,f.read);
  const vectors=nativeHostReferenceCases(f.entries,f.read,f.manifest.nativeHostInputs).filter(v=>v.id.endsWith('::f_make'));
  assert.ok(vectors.some(v=>v.expected[1].join(',')==='55296,124,55296'));
  const changed=fixture('',{...raw,'id.ts':core.replace('return v as T',"return (v+'!') as T")},[['label.ts','Label','String']]);
  assert.ok(!changed.generated.modules.has('consumer.ts'));
});
