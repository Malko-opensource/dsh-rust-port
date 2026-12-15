import test from 'node:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import ts from 'typescript';
import {nativeByteGuards} from './native-byte-guards.mjs';
import {byteGuardProbe,byteGuardReference} from './native-byte-guard-parity.mjs';
import {wireModuleId} from './wire-catalog.mjs';
const a='packages/one/format',b='packages/one/user',target=a+'/src/header.ts',wrapper=b+'/src/guard.ts',consumer=b+'/src/reader.ts',spec='@example/format/header';
const header=`export function measure(bytes:Uint8Array,limit:number):number {
  const data=Buffer.from(bytes.buffer,bytes.byteOffset,bytes.byteLength);
  if(data.length<24||data.toString('ascii',0,4)!=='RIFF'||data.readUInt16LE(20)!==1)throw new Error('bad');
  const seconds=(data.length-8)/4;
  if(seconds>limit)throw new Error(\`duration \${limit}\`);
  return seconds;
}`;
const inner=`import {measure as read} from '@example/format/header';
export const names:readonly string[]=['auto','other'];
export class FormatFailure extends Error {}
export function checked(bytes:Uint8Array,key:string,budget:number):number {
  if(!names.includes(key))throw new FormatFailure('key');
  if(bytes.byteLength>budget)throw new FormatFailure('size');
  try{return read(bytes,budget/4)}catch(e){throw new FormatFailure('wrapped',{cause:e})}
}`;
const client="import { checked as inspect } from './guard.ts'; export function read(view:Uint8Array){return inspect(view,'auto',50)}";
const hash=s=>{const bytes=Buffer.from(s);return createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');};
function fixture(source=header,body=inner,caller=client){
  const sources=new Map([[target,source],[wrapper,body],[consumer,caller]]),candidates=new Set([target,wrapper]);
  const base={compilerOptions:{target:'es2024',module:'esnext',moduleResolution:'bundler',strict:true,declaration:true,rewriteRelativeImportExtensions:true,
    allowImportingTsExtensions:true,verbatimModuleSyntax:false,paths:{[spec]:['./'+target]}}};
  const pkg={name:'@example/format',type:'module',exports:{'./header':{types:'./lib/types/header.d.ts',default:'./lib/types/header.js'}},files:['lib/types/**/*.js']};
  const buildInputs=new Map([['tsconfig.base.json',JSON.stringify(base)],[a+'/package.json',JSON.stringify(pkg)]]);
  for(const dir of [a,b])buildInputs.set(dir+'/tsconfig.json',JSON.stringify({extends:'../../../tsconfig.base.json',compilerOptions:{rootDir:'src',outDir:'lib/types'},include:['src']}));
  const tracked=new Map([...sources,...buildInputs].map(([p,s])=>[p,{blob:hash(s)}]));
  const hostDeclarations=[...sources].map(([path,s])=>{const project=path.split('/src/')[0]+'/tsconfig.json';return {path,project,sourceBlob:hash(s),configBlob:tracked.get(project).blob,
    emittedPaths:[path.replace('/src/','/lib/types/').replace(/\.ts$/,'.d.ts')],declaration:ts.transpileDeclaration(s,{fileName:path,compilerOptions:{target:ts.ScriptTarget.ES2024}}).outputText};});
  const errorModules=[{path:wrapper,module:wireModuleId(wrapper),gitBlob:hash(body),classes:[{name:'FormatFailure',base:'Error',implicit:true,parents:[]}]}];
  const tree=ts.createSourceFile(wrapper,body,99,true),arr=tree.statements.filter(ts.isVariableStatement)[0].declarationList.declarations[0].initializer;
  const initializerModules=[{path:wrapper,module:wireModuleId(wrapper),gitBlob:hash(body),items:[{name:'names',symbol:'init_names',exported:true,start:arr.getStart(tree),end:arr.end}]}];
  return {sources,options:{eligible:sources,candidates,buildInputs,tracked,hostDeclarations,errorModules,initializerModules}};
}
const go=({sources,options})=>nativeByteGuards(sources,options);
test('full byte-reader slice binds a direct packaged JS export, proven read range, realm Error and true emitted calls',()=>{
  const f=fixture(),out=go(f);assert.deepEqual(out.coverage,{candidates:2,whole:2,functions:2,calls:2});
  const rows=[...out.modules].map(([path,r])=>({...r,path,module:wireModuleId(path)}));
  assert.equal(rows[0].consumers[0].local,'read');assert.equal(rows[1].consumers[0].local,'inspect');
  assert.match(rows[1].rust,/NativeCause::from_error\(caught\)/);assert(out.inputs.includes(a+'/package.json'));
  const expected=byteGuardReference(rows,r=>f.sources.get(r.path));
  assert.equal(expected[0][3].class,'Error');assert(expected.some(v=>v[3]?.cause?.class==='Error'));
  assert(expected.some(v=>typeof v[3]==='string'));assert(byteGuardProbe(rows).includes(rows[0].consumers[0].symbol));
});
test('unchecked reads, reordered checks, conflicting package exports, untracked constructors and shadowed callers stay open',()=>{
  for(const s of [header.replace('data.length<24','data.length<21'),header.replace('data.length<24||',''),
    header.replace('readUInt16LE','readInt16LE'),header.replace("'ascii'","'utf8'"),header.replace('bytes.byteOffset','0'),
    header.replace('limit:number','Buffer:number,limit:number'),header+"\nboot();"]){assert.equal(go(fixture(s)).modules.size,0,s);}
  const pkg=fixture();const p=a+'/package.json',v=JSON.parse(pkg.options.buildInputs.get(p));v.exports['./header'].import='./other.js';
  const raw=JSON.stringify(v);pkg.options.buildInputs.set(p,raw);pkg.options.tracked.set(p,{blob:hash(raw)});assert.equal(go(pkg).modules.size,0);
  const noClass=fixture();noClass.options.errorModules=[];assert(!go(noClass).modules.has(wrapper));
  const shadowed=go(fixture(header,inner,client.replace('read(view:Uint8Array)','read(view:Uint8Array,inspect:Function)')));
  assert(!shadowed.modules.has(wrapper));
  const drift=fixture();drift.options.hostDeclarations[0].declaration=drift.options.hostDeclarations[0].declaration.replace('Uint8Array','Uint16Array');assert.equal(go(drift).modules.size,0);
});
