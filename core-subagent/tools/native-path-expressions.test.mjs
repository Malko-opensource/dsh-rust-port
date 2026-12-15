import assert from 'node:assert/strict';import test from 'node:test';import {blob} from './native-host-types.mjs';
import {nativePathExpressions} from './native-path-expressions.mjs';import {independentPathCensus} from './native-path-expressions-proof.mjs';
import {pathCases,nativeBuiltinCases} from './native-path-expressions-parity.mjs';
function fixture(src,occupiedRanges=new Map(),claimedJoins=new Map()){
 const path='pkg/src/paths.ts',raw=Buffer.from(src),sources=new Map([[path,raw]]),project='pkg/tsconfig.json',configBlob=blob(Buffer.from('{}'));
 const result=nativePathExpressions(sources,{hostDeclarations:[{path,sourceBlob:blob(raw),declaration:'',project,configBlob}],projects:[{path:project,gitBlob:configBlob}],occupiedRanges,claimedJoins});
 return {...result,rows:[...result.modules].map(([path,v])=>({path,source:path,...v})),read:p=>sources.get(p)};
}
const sample="import {dirname as parent,isAbsolute,extname,basename} from 'node:path';export function parentDir(file:string){return parent(file)} export function guard(a:string,b:string){return isAbsolute(a)||isAbsolute(b)} export function composite(x:string){return extname(basename(x))==='.'} export function shadow(parent:(x:string)=>string,x:string){return parent(x)}";
test('path expressions use lexical builtin aliases, compile nested operands and retain short-circuit evaluation',()=>{
 const r=fixture(sample),m=r.rows[0];assert.equal(m.whole,false);assert.deepEqual(m.sites.map(s=>s.declaration.name),['parentDir','guard','composite']);
 assert.equal(r.coverage.calls,5);assert.equal(independentPathCensus(r.rows,r.read).builtinCalls,5);assert.equal(r.coverage.rustExpressions,3);
 const vectors=pathCases(r.rows,r.read);assert.ok(vectors.some(c=>c.inputs.length===2&&c.log.length===1&&c.expected===true));
 assert.ok(vectors.some(c=>c.fail===0&&c.log.length===1&&c.expected===null));assert.ok(nativeBuiltinCases().length>700);
});
test('variadic joins preserve platform, argument order and the empty-argument result',()=>{
 const src="import {join as append,dirname} from 'node:path/win32'; export function together(a:string,b:string){return append(a,dirname(b),'tail')} export function empty(){return append()}";
 const r=fixture(src),[mod]=r.rows;
 assert.equal(r.coverage.methods.join,2);
 assert.equal(r.coverage.completeFunctions,2);
 const cases=pathCases(r.rows,r.read);
 const empty=mod.sites.find(site=>site.declaration.name==='empty');
 assert.ok(cases.filter(row=>row.site===empty.range[0]).every(row=>row.expected.length===1&&row.expected[0]===46));
 const failed=cases.find(row=>row.inputs.length===2&&row.fail===1);
 assert.deepEqual([failed.expected,failed.log],[null,[0,1]]);
 assert.match(r.files.get('runtime/src/native_path_expressions/operations.rs'),/Flavor::Windows\.join\(/u);
 assert.equal(fixture("import {join} from 'node:path'; export function unsupported(parts:string[]){return join(...parts)}").coverage.calls,0);
 const enclosing=mod.sites.find(site=>site.declaration.name==='together');
 const claimed=fixture(src,new Map(),new Map([[mod.path,new Set([enclosing.range.join(':')])]]));
 assert.deepEqual(claimed.coverage.methods,{join:1,dirname:1});
});
test('unknown modules, complex operands and overlapping prior owners are excluded',()=>{
 const src=sample+";let unread=parent(readFile());";const r=fixture(src);assert.equal(r.coverage.calls,5);
 assert.equal(fixture(src.replace('node:path','./other.ts')).coverage.calls,0);
 const range=r.rows[0].sites[0].declaration.range,after=fixture(src,new Map([['pkg/src/paths.ts',[range]]]));
 assert.equal(after.coverage.calls,4);assert.equal(after.coverage.completeFunctions,2);
 assert.equal(fixture("import type {dirname} from 'node:path'; type T=typeof dirname;").coverage.calls,0);
});
