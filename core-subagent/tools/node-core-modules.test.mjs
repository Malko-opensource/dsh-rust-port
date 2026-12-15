import test from 'node:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import ts from 'typescript';
import {nodeCoreModules} from './node-core-modules.mjs';
import {nodeCoreProbe} from './node-core-parity.mjs';

const root='packages/example/core',file=root+'/src/codec.ts',caller=root+'/src/use.ts',config=root+'/tsconfig.json';
const sample=`import {createHash as make} from 'node:crypto';
export const SCALE = 2;
export function word(input: string): number {
  const digest = make('sha256').update('a').update(input, 'utf-8').digest();
  return digest.readUInt32BE(28) % SCALE;
}
export function tag(payload: Uint8Array): string {
  return make('sha1').update(payload).digest('base64url').slice(0, 6);
}`;
const use=`import {word as digestWord,tag} from './codec.ts';
export const first = digestWord('hello'); export const second = tag(new Uint8Array());`;
const blob=s=>{const b=Buffer.from(s);return createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');};
function fixture(src=sample,consumer=use){
  const sources=new Map([[file,src],[caller,consumer]]);
  const hostSolution=JSON.stringify({references:[{path:'./'+root}]});
  const buildInputs=new Map([['tsconfig.base.json',JSON.stringify({compilerOptions:{target:'ES2024',module:'ESNext',moduleResolution:'bundler',
    declaration:true,strict:true,allowImportingTsExtensions:true,rewriteRelativeImportExtensions:true,verbatimModuleSyntax:false}})],
    [config,JSON.stringify({extends:'../../../tsconfig.base.json',compilerOptions:{rootDir:'src',outDir:'lib/types'},include:['src']})]]);
  const tracked=new Map([...sources,...buildInputs,['tsconfig.host.json',hostSolution]].map(([p,s])=>[p,{blob:blob(s)}]));
  const hostDeclarations=[...sources].map(([path,source])=>({path,project:config,sourceBlob:blob(source),configBlob:tracked.get(config).blob,
    declaration:ts.transpileDeclaration(source,{fileName:path,compilerOptions:{target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext}}).outputText}));
  return {sources,options:{tracked,hostSolution,buildInputs,hostDeclarations,candidates:new Set([file]),eligible:new Set(sources.keys())}};
}
function compile(x){return nodeCoreModules(x.sources,x.options);}
test('whole Node core module binds the exact host ABI, emitted relative import and each called export',()=>{
  const x=fixture(),result=compile(x),r=result.modules.get(file);
  assert.ok(r?.whole);assert.equal(result.coverage.functions,2);assert.equal(result.coverage.callSites,2);
  assert.deepEqual(result.inputs.sort(),[file,caller,config,'tsconfig.host.json','tsconfig.base.json'].sort());
  assert.deepEqual(r.consumers.map(c=>[c.owner,c.export,c.local,c.specifier]),[[caller,'word','digestWord','./codec.js'],[caller,'tag','tag','./codec.js']]);
  assert.equal(r.hostDeclaration.configBlob,x.options.tracked.get(config).blob);
  assert.equal(r.consumers[1].hostDeclaration.sourceBlob,x.options.tracked.get(caller).blob);
  assert.match(r.rust,/u32::from_be_bytes/);assert.match(r.rust,/super::sha256/);assert.match(r.rust,/super::sha1/);
  assert.equal(r.operations.length,2);
  const probe=nodeCoreProbe([{path:file,module:'test_module',...r}]);assert.match(probe,/test_module::f_word/);assert.match(probe,/test_module::C_SCALE/);
  assert.equal(compile(fixture(sample.replace("import {createHash as make}",'import * as core').replaceAll("make('","core.createHash('"))).modules.size,1);
});
test('does not complete an unproved or non-pure module or a consumer-only spelling',()=>{
  for(const src of [
    sample.replace("'sha256'","'md5'"), sample.replace('readUInt32BE(28)','readUInt32BE(29)'),sample.replace('readUInt32BE(28)','readUInt32BE(SCALE + 30)'),
    sample.replace("input, 'utf-8'","input, 'hex'"),sample.replace("digest('base64url')","digest('latin1')"),
    sample.replace("const digest =", "const make = (algo: string) => other(algo); const digest ="),
    sample+"\nexport interface Extra {x:number}",sample+"\nsideEffect()",sample+"\nimport './setup.ts'",
    sample+"\nexport {word as other}",sample+"\nfunction cycle(x:string):string { return cycle(x) }",
  ])assert.equal(compile(fixture(src)).modules.size,0,src);
  for(const consumer of [use.replace("digestWord('hello')","123"),use.replace("digestWord('hello')","((digestWord:()=>number)=>digestWord())(()=>1)"),
    use.replace("from './codec.ts'","from 'different'")])assert.equal(compile(fixture(sample,consumer)).modules.size,0);
  const absent=fixture();absent.options.hostDeclarations.shift();assert.equal(compile(absent).modules.size,0);
  const drift=fixture();drift.options.hostDeclarations[0].declaration=drift.options.hostDeclarations[0].declaration.replace('word(input: string)','word(input: number)');
  assert.equal(compile(drift).modules.size,0);
  const stale=fixture();stale.options.tracked.set(config,{blob:'f'.repeat(40)});assert.throws(()=>compile(stale),/Changed original Node core input/);
  const empty=fixture();empty.options.hostSolution='{"references":[]}';empty.options.tracked.set('tsconfig.host.json',{blob:blob(empty.options.hostSolution)});assert.equal(compile(empty).modules.size,0);
});
