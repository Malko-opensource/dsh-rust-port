import assert from 'node:assert/strict';
import test from 'node:test';
import {createHash} from 'node:crypto';
import ts from 'typescript';
import {nodeCoreModules} from './node-core-modules.mjs';
import {nodeCoreProbe,nodeCoreReference} from './node-core-parity.mjs';

const pkg='packages/example/format',config=pkg+'/tsconfig.host.json',file=pkg+'/src/codec.ts',use=pkg+'/src/use.ts';
const codec=`export function show(bytes:Uint8Array):string {
  return Buffer.from(bytes).toString('base64').replaceAll('+','-').replaceAll('/','_').replace(/=+$/u,'');
}
export function anyBytes(text:string):Buffer {
  return Buffer.from(text.replaceAll('-','+').replaceAll('_','/')+'='.repeat((4-text.length%4)%4),'base64');
}
export function canonical(text:string):Buffer|undefined {
  if (!/^[A-Za-z0-9_-]+$/u.test(text) || text.length % 4 === 1) return undefined;
  const bytes=anyBytes(text);
  return show(bytes)===text?bytes:undefined;
}`;
const consumer="import {show,canonical,anyBytes} from './codec.ts'; export const encode=()=>show(new Uint8Array()); export const decode=()=>[canonical('QQ'),anyBytes('AB')];";
const blob=s=>{const b=Buffer.from(s);return createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');};
function fixture(source=codec,include=['src/*.ts'],exclude=[],usage=consumer){
  const sources=new Map([[file,source],[use,usage]]),hostSolution=JSON.stringify({references:[{path:'./'+config}]});
  const buildInputs=new Map([['tsconfig.base.json',JSON.stringify({compilerOptions:{module:'ESNext',target:'ES2024',moduleResolution:'bundler',
    verbatimModuleSyntax:false,rewriteRelativeImportExtensions:true,allowImportingTsExtensions:true,strict:true,declaration:true}})],
    [config,JSON.stringify({extends:'../../../tsconfig.base.json',compilerOptions:{rootDir:'src',outDir:'lib/types'},include,exclude})]]);
  const tracked=new Map([...sources,...buildInputs,['tsconfig.host.json',hostSolution]].map(([p,s])=>[p,{blob:blob(s)}]));
  const hostDeclarations=[...sources].map(([path,s])=>({path,project:config,sourceBlob:blob(s),configBlob:tracked.get(config).blob,
    declaration:ts.transpileDeclaration(s,{fileName:path,compilerOptions:{target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext}}).outputText}));
  return {sources,options:{tracked,buildInputs,hostSolution,hostDeclarations,candidates:new Set([file]),eligible:new Set(sources.keys())}};
}
const run=x=>nodeCoreModules(x.sources,x.options);
test('complete byte codecs keep guarded, optional and forgiving return paths and their callers',()=>{
  const input=fixture(),result=run(input),r=result.modules.get(file);
  assert(r.whole);assert.deepEqual(r.builtins,['Buffer']);assert.deepEqual(r.dependencies,[]);
  assert.deepEqual(r.functions.map(f=>[f.name,f.type]),[['show','string'],['anyBytes','buffer'],['canonical','maybe-buffer']]);
  assert.equal(r.consumers.length,3);assert.equal(r.hostDeclaration.project,config);
  assert.match(r.rust,/Option<Vec<u8>>/);assert.match(r.rust,/super::decode_base64/);
  const row={...r,path:file,module:'codec'},reference=nodeCoreReference([row],rr=>input.sources.get(rr.path));
  const values=n=>new Map(reference.filter(q=>q[1]===n).map(q=>[q[2],q[3]]));
  const strict=values('canonical'),raw=values('anyBytes');
  assert([...strict].some(([i,v])=>v===null&&Array.isArray(raw.get(i))&&raw.get(i).length));
  assert([...strict].some(([i,v])=>Array.isArray(v)&&v.length&&JSON.stringify(v)===JSON.stringify(raw.get(i))));
  assert.match(nodeCoreProbe([row]),/codec::f_canonical/);
});
test('declines effects, unbounded repeat counts, wrong intrinsics, cycles and uncovered source surfaces',()=>{
  for(const src of [
    codec+"\nexport const extra=1;",
    codec+"\nimport './effects.ts';",
    codec+"\nexport interface Extra {a:string}",
    codec.replace('function anyBytes(text:string)','function anyBytes(Buffer:string)').replace("text.replaceAll('-','+')","Buffer.replaceAll('-','+')"),
    codec.replace("repeat((4-text.length%4)%4)","repeat(text.length)"),
    codec.replace("const bytes=anyBytes(text);","const bytes=canonical(text);"),
    codec.replace("return Buffer.from(bytes)","note(); return Buffer.from(bytes)"),
    codec.replace("Buffer.from(bytes).toString('base64')","bytes.toString('base64')"),
  ])assert.equal(run(fixture(src)).modules.size,0);
  assert.equal(run(fixture(codec,['src/other'])).modules.size,0);
  assert.equal(run(fixture(codec,['src'],['src/codec.ts'])).modules.size,0);
  assert.equal(run(fixture(codec,['src'],[],consumer.replace("canonical('QQ')","'unobserved'"))).modules.size,0);
  assert.equal(run(fixture(codec,['src'],[],consumer.replace("canonical('QQ')","canonical(...other)"))).modules.size,0);
  const drift=fixture();drift.options.hostDeclarations[0].declaration=drift.options.hostDeclarations[0].declaration.replace('Buffer | undefined','Buffer');
  assert.equal(run(drift).modules.size,0);
});
