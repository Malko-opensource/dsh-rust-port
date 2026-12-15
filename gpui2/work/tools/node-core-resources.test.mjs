import assert from 'node:assert/strict';
import test from 'node:test';
import {createHash} from 'node:crypto';
import ts from 'typescript';
import {nodeCoreModules} from './node-core-modules.mjs';
import {nodeCoreProbe,nodeCoreReference} from './node-core-parity.mjs';

const root='packages/sample/sidecar',owner=root+'/src/values.ts',caller=root+'/src/index.ts',config=root+'/tsconfig.json';
const original=`import {fileURLToPath as filename} from 'node:url';
import type {Pin as Descriptor} from 'ordinary-types';
export const ENTRY=filename(new URL('../docs/example.md',import.meta.url));
export const RESOURCE: Descriptor={ 'order': ['one','two'], size: 12, text: '\\uD800' };`;
const declaration="import type {Pin as Descriptor} from 'ordinary-types'; export declare const ENTRY:string; export declare const RESOURCE:Descriptor;";
const use="import {ENTRY as e,RESOURCE as r} from './values.ts'; export function options(){return {entry:e, data:r}}";
const blob=s=>{const b=Buffer.from(s);return createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');};
function compile(source=original,consumer=use,dts=declaration){
  const sources=new Map([[owner,source],[caller,consumer]]);
  const hostSolution=JSON.stringify({references:[{path:'./'+root}]});
  const buildInputs=new Map([['tsconfig.base.json',JSON.stringify({compilerOptions:{target:'ES2024',module:'ESNext',moduleResolution:'bundler',strict:true,
    allowImportingTsExtensions:true,rewriteRelativeImportExtensions:true,verbatimModuleSyntax:false,declaration:true}})],
    [config,JSON.stringify({extends:'../../../tsconfig.base.json',compilerOptions:{rootDir:'src',outDir:'lib/types'},include:['src']})]]);
  const tracked=new Map([...sources,...buildInputs,['tsconfig.host.json',hostSolution]].map(([p,s])=>[p,{blob:blob(s)}]));
  const hostDeclarations=[...sources].map(([path,s])=>({path,sourceBlob:blob(s),project:config,configBlob:blob(buildInputs.get(config)),
    declaration:path===owner?dts:ts.transpileDeclaration(s,{fileName:path,compilerOptions:{target:ts.ScriptTarget.ES2024}}).outputText}));
  return nodeCoreModules(sources,{buildInputs,hostSolution,tracked,hostDeclarations,candidates:new Set([owner]),eligible:sources});
}
test('module URL and mutable public literal share an ESM instance across source-bound consumer reads',()=>{
  const result=compile(),row={...result.modules.get(owner),path:owner,module:'sample'};
  assert.equal(result.coverage.resourceModules,1);
  assert.equal(row.whole,true);
  assert.deepEqual(row.consumers.map(v=>[v.owner,v.export,v.property]),[[caller,'ENTRY','entry'],[caller,'RESOURCE','data']]);
  const expected=nodeCoreReference([row],()=>original);
  assert.equal(expected.length,13);
  const path=v=>String.fromCharCode(...v[3][0].text);
  assert.equal(path(expected[0]),'C:\\Program Files\\DSH\\node_modules\\pkg\\docs\\example.md');
  assert.equal(path(expected[3]),'\\\\bücher.test\\share\\pkg\\docs\\example.md');
  assert.deepEqual(expected[6][3].code,'ERR_INVALID_FILE_URL_PATH');
  assert.equal(expected[8][3].name,'URIError');
  assert.equal(expected[12][3].code,'ERR_INVALID_URL');
  assert.deepEqual(expected[0][3][1].object.at(-1)[1],{text:[0xd800]});
  const probe=nodeCoreProbe([row]);
  for(const site of row.consumers)assert(probe.includes('sample::'+site.symbol+'('));
  assert.match(probe,/Rc::ptr_eq/);
});
test('rejects effectful or shadowed dependencies, unknown export types, wrong URL and missing consumer bindings',()=>{
  const invalid=[
    [original+"\nimport './side-effect.ts'"], [original+"\nexport interface Extra { key:string }"],
    [original.replace("import.meta.url","globalThis.path")], [original.replace('../docs/example.md','../%2e%2e/foo')],
    [original.replace('new URL','new LocalURL')], [original.replace("size: 12","size: count()")],
    [original.replace('import type','import')],
    [original,use.replace('data:r','data:undefined')],
    [original,use.replace('options()','options(r:any)')],
    [original,use,declaration.replace('ordinary-types','other-types')],
    [original,use,declaration+" export declare function other():void;"],
  ];
  for(const args of invalid)assert.equal(compile(...args).coverage.whole,0);
});
