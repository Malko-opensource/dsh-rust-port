import assert from 'node:assert/strict';
import test from 'node:test';
import {createHash} from 'node:crypto';
import ts from 'typescript';
import {nativeErrnoPredicates,errnoSystemBinding,errnoRegistry} from './native-errno-predicates.mjs';
import {errnoPredicateReference,errnoPredicateProbe} from './native-errno-parity.mjs';
const path='packages/sample/src/files.ts';
const source=`
export function access(e:unknown): boolean {
  return e instanceof Error && 'code' in e && (e.code === 'EACCES'||e.code === 'EPERM')
}
export function missing(e:unknown):boolean {
  return (e as {code?:string}|null)?.code === 'ENOENT'
}
export function read():void {
  try { load() } catch (caught) {
    if ((caught as {code:string}).code !== 'ENOENT') crash(caught)
    if (typeof caught === 'object' && caught !== null && 'code' in caught && caught.code === 'EEXIST') report()
  }
}`;
function compile(s=source,extra={}) {
  const bytes=Buffer.from(s),sourceBlob=createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
  const hostDeclarations=[{path,sourceBlob,declaration:'export declare function access(e: unknown): boolean;',project:'packages/sample/tsconfig.json'}];
  return nativeErrnoPredicates(new Map([[path,bytes]]),{hostDeclarations,...extra});
}
test('catch conditions lower the bound variable, optional access, strict comparisons, trap exceptions and repeat reads',()=>{
  const out=compile();assert.equal(out.coverage.files,1);assert.equal(out.coverage.sites,4);assert.equal(out.coverage.functions,2);assert.equal(out.coverage.complete,0);
  const r={path,...out.modules.get(path)};
  const [access,missing,direct,plain]=r.sites;
  assert.deepEqual(access.codes,['EACCES','EPERM']);assert(missing.system);assert(!plain.system);
  const expected=errnoPredicateReference([r],()=>source,{filesystem:false}).observations;
  const find=(s,code,mode)=>expected.find(v=>v[1]===s.symbol&&v[2]===code&&v[3]===mode)[4];
  assert.deepEqual(find(access,'EPERM','change'),[true,['prototype','has:code','get:code','get:code']]);
  assert.deepEqual(find(access,'EPERM','throw-prototype'),['marker',['prototype']]);
  assert.deepEqual(find(access,'EPERM','throw-has'),['marker',['prototype','has:code']]);
  assert.deepEqual(find(access,'EPERM','throw-read'),['marker',['prototype','has:code','get:code']]);
  assert.deepEqual(find(access,'EPERM','foreign-error'),[false,[]]);
  assert.deepEqual(find(missing,'ENOENT','null'),[false,[]]);assert.deepEqual(find(direct,'ENOENT','undefined'),['TypeError',[]]);
  assert.deepEqual(find(plain,'EEXIST','inherited'),[true,[]]);assert.deepEqual(find(plain,'EEXIST','function'),[false,[]]);
  const root=ts.createSourceFile(path,source,99,true),body=root.statements[1].body.statements[0].expression;
  assert.equal(errnoSystemBinding(root,body),'crate::errno_predicates::'+r.module+'::io_'+missing.symbol);
  assert(errnoPredicateProbe([r]).includes('::io_'+direct.symbol));assert(errnoRegistry(out.support,[r]).includes('pub mod '+r.module));
});
test('effects, shadowed globals, mixed operands and unchecked methods do not lower',()=>{
  for(const s of [
    'function f(e:unknown){return e instanceof OtherError && e.code==="ENOENT"}',
    'function f(e:unknown,Error:Function){return e instanceof Error && e.code==="ENOENT"}',
    'function f(a:unknown,b:unknown){return a instanceof Error && b.code==="ENOENT"}',
    'function f(a:unknown){return a.code()=="ENOENT"}',
    'function f(a:unknown){return a.code == "ENOENT"}',
    'function f(a:unknown){return a.code==="ENOENT" && count()}',
    'function f(a:unknown){return transform(a).code==="ENOENT"}',
    'function f(a:unknown){return a.code===getCode()}'])assert.equal(compile(s).modules.size,0,s);
  assert.throws(()=>compile(source,{tracked:new Map([[path,{blob:'stale'}]])}),/Changed errno predicate/);
  assert.equal(compile(source,{hostDeclarations:[]}).modules.size,0);
});
