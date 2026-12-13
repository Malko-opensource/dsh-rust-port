import assert from 'node:assert/strict';
import test from 'node:test';
import ts from 'typescript';
import {createHash} from 'node:crypto';
import {nodeCoreModules} from './node-core-modules.mjs';
import {nodeCoreProbe,nodeCoreReference} from './node-core-parity.mjs';
const pkg='packages/example/data',config=pkg+'/tsconfig.json',owner=pkg+'/src/object.ts',types=pkg+'/src/types.ts',barrel=pkg+'/src/index.ts';
const record='export interface Info { count:number }';
const alias='export type Json=null|boolean|number|string|Json[]|{[key:string]:Json};';
const code=`import type {Json,Info} from './types.ts';
export class Item { readonly [key:string]:Json; readonly item:Readonly<Info>; readonly label:string;
 constructor(label:string,item:Info){this.item=item;this.label=label;Object.freeze(this)} }`;
const usage="export {Item as Metadata} from './object.ts';";
const blob=s=>{const b=Buffer.from(s);return createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');};
function fixture(source=code,table=alias+record,caller=usage){
  const sources=new Map([[owner,source],[types,table],[barrel,caller]]);
  const hostSolution=JSON.stringify({references:[{path:'./'+pkg}]});
  const buildInputs=new Map([['tsconfig.base.json',JSON.stringify({compilerOptions:{target:'ES2024',module:'ESNext',moduleResolution:'bundler',strict:true,
    allowImportingTsExtensions:true,rewriteRelativeImportExtensions:true,verbatimModuleSyntax:false,declaration:true}})],
    [config,JSON.stringify({extends:'../../../tsconfig.base.json',compilerOptions:{rootDir:'src',outDir:'lib/types'},include:['src']})]]);
  const tracked=new Map([...sources,...buildInputs,['tsconfig.host.json',hostSolution]].map(([p,s])=>[p,{blob:blob(s)}]));
  const hostDeclarations=[...sources].map(([path,s])=>({path,sourceBlob:blob(s),project:config,configBlob:blob(buildInputs.get(config)),externalScopes:{},
    emittedPaths:[path.replace('/src/','/lib/types/').replace(/\.ts$/,'.d.ts')],declaration:ts.transpileDeclaration(s,{fileName:path,compilerOptions:{target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext}}).outputText}));
  const publicTypeModules=[{path:types,module:'sample',gitBlob:blob(table),types:[{name:'Info',publicDeclaration:true,shape:'record',
    rust:'crate::public_types::sample::T_Info',fields:[{name:'count',id:'f_count',rust:'f64',readonly:false}]}]}];
  return {sources,options:{hostDeclarations,publicTypeModules,tracked,eligible:sources,candidates:new Set([owner]),buildInputs,hostSolution}};
}
const compile=f=>nodeCoreModules(f.sources,f.options);
test('shallow frozen data class retains its constructor, reexport, exact own fields and live input record',()=>{
  const f=fixture(),out=compile(f),row={...out.modules.get(owner),module:'sample',path:owner};
  assert(row.whole);assert.deepEqual(row.frozen.inputs,[types]);assert.deepEqual(row.frozen.fields.map(x=>x.param),[1,0]);
  assert.equal(row.consumers[0].local,'Metadata');assert(out.inputs.includes(barrel));
  assert.match(row.rust,/pub fn f_count\(&self\)->f64/);assert.doesNotMatch(row.rust,/pub fn set_/);
  const expected=nodeCoreReference([row],r=>f.sources.get(r.path));
  assert.equal(expected.length,3);
  assert.deepEqual(expected[0][3],{keys:['item','label'],values:[['item',false,true,false,[true,100]],['label',false,true,false,[]]],frozen:true,distinct:true,here:true,other:false,missing:true});
  assert(nodeCoreProbe([row]).includes('sample::'+row.consumers[0].symbol+'(&realm)'));
});
test('requires exact final shallow freeze, concrete types, assign-once fields, erased imports and a real reexport',()=>{
  for(const f of [
    fixture(code.replace('Object.freeze(this)','Object.seal(this)')),
    fixture(code.replace('Object.freeze(this)','Object.freeze(item)')),
    fixture(code.replace('this.item=item','this.item={...item}')),
    fixture(code.replace('this.label=label','this.label=sideEffect(label)')),
    fixture(code.replace('readonly label','label')),
    fixture(code.replace('constructor(label:string,item:Info)','constructor(label:string,item:Info,Object=globalThis.Object)')),
    fixture(code.replace('import type','import')),
    fixture(code,alias.replace('Json[]','number[]')+record),
    fixture(code,alias+record,'export type {Item} from "./object.ts";'),
  ])assert.equal(compile(f).coverage.whole,0);
  const changed=fixture();changed.options.hostDeclarations[0].declaration=changed.options.hostDeclarations[0].declaration.replace('label: string','label: number');
  assert.equal(compile(changed).coverage.whole,0);
});
