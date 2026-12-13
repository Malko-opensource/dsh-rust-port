import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import test from 'node:test';
import ts from 'typescript';
import {nodeCoreModules} from './node-core-modules.mjs';
import {nodeCoreProbe,nodeCoreReference} from './node-core-parity.mjs';
const pkg='packages/example/message',file=pkg+'/src/render.ts',types=pkg+'/src/types.ts',owner=pkg+'/src/owner.ts';
const config=pkg+'/tsconfig.json';
const signature='export interface Input { title:string; count:number } export interface Words {type:"words";text:string} export type Block=Words;';
const code=`import type {Input,Block} from './types.ts';
const boundary='<'+'!';
export function render(row:Input, suffix?:string):Block[] {
 const heading=\`\${JSON.stringify(row.title)}:\${row.count}\`;
 const text=suffix===undefined?boundary+heading:heading+JSON.stringify(suffix);
 return [{type:'words',text}];
}`;
const usage="import {render as draw} from './render.ts'; import type {Input} from './types.ts'; export function run(x:Input){return [draw(x),draw(x,'')]}";
const blob=s=>{const b=Buffer.from(s);return createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');};
function fixture(source=code,table=signature,caller=usage){
  const sources=new Map([[file,source],[types,table],[owner,caller]]),hostSolution=JSON.stringify({references:[{path:'./'+pkg}]});
  const buildInputs=new Map([['tsconfig.base.json',JSON.stringify({compilerOptions:{target:'ES2024',module:'ESNext',moduleResolution:'bundler',strict:true,
    allowImportingTsExtensions:true,rewriteRelativeImportExtensions:true,verbatimModuleSyntax:false,declaration:true}})],
    [config,JSON.stringify({extends:'../../../tsconfig.base.json',compilerOptions:{rootDir:'src',outDir:'lib/types'},include:['src']})]]);
  const tracked=new Map([...sources,...buildInputs,['tsconfig.host.json',hostSolution]].map(([p,s])=>[p,{blob:blob(s)}]));
  const hostDeclarations=[...sources].map(([path,s])=>({path,sourceBlob:blob(s),project:config,configBlob:tracked.get(config).blob,externalScopes:{},
    emittedPaths:[path.replace('/src/','/lib/types/').replace(/\.ts$/,'.d.ts')],declaration:ts.transpileDeclaration(s,{fileName:path,compilerOptions:{target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext}}).outputText}));
  const publicTypeModules=[{path:types,module:'port_example',gitBlob:blob(table),types:[{name:'Input',publicDeclaration:true,shape:'record',rust:'crate::public_types::port_example::T_Input',
    fields:[{name:'title',optional:false,rust:'crate::wire::WireText',id:'f_title'},{name:'count',optional:false,rust:'f64',id:'f_count'}]}]}];
  return {sources,opts:{tracked,buildInputs,hostSolution,hostDeclarations,publicTypeModules,candidates:new Set([file]),eligible:sources}};
}
const compile=x=>nodeCoreModules(x.sources,x.opts);
test('host data rendering closes the complete module, concrete typed getter and two native invocation sites',()=>{
  const x=fixture(),result=compile(x),r=result.modules.get(file);
  assert(r.whole);assert.deepEqual(r.rendered.result,{path:types,name:'Block',blob:blob(signature)});
  assert.match(r.rust,/impl Fields0 for crate::public_types::port_example::T_Input/);
  assert.deepEqual(r.consumers.map(c=>c.arity),[1,2]);
  assert.match(r.rust,/f_render\(arg0, None\)/);
  const row={...r,path:file,module:'fixture'};const probe=nodeCoreProbe([row]);
  for(const site of r.consumers)assert(probe.includes('fixture::'+site.rust+'('));
  const expected=nodeCoreReference([row],r=>x.sources.get(r.path));
  assert.equal(expected.length,18);assert(expected.every(r=>r[3][0].length===2));
});
test('effectful globals, erased-type drift, incorrect variant and unproved Rust member fail closed',()=>{
  for(const x of [
    fixture(code.replace("const boundary='<'+'!';","const boundary=effect();")),
    fixture(code.replace("type:'words'","type:'other'")),
    fixture(code.replace('JSON.stringify(row.title)','JSON.stringify(row)')),
    fixture(code.replace('row.count','row.unlisted')),
    fixture(code+"\nexport interface Extra { enabled:boolean }"),
    fixture(code,signature,usage.replaceAll('draw(x','other(x')),
  ])assert.equal(compile(x).coverage.whole,0);
  const absent=fixture();absent.opts.publicTypeModules=[];assert.equal(compile(absent).coverage.whole,0);
  const drift=fixture();drift.opts.hostDeclarations[0].declaration=drift.opts.hostDeclarations[0].declaration.replace('Block[]','Input[]');
  assert.equal(compile(drift).coverage.whole,0);
});
