import './native-import-text.test.mjs';
import './native-profile-bodies.test.mjs';
import './native-callback-handlers.test.mjs';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import test from 'node:test';
import {nativeImportModules} from './native-import-modules.mjs';
import {nativeImportSourcePaths,verifyNativeImportBindings} from './reference-native-imports.mjs';

const p=name=>'test/src/'+name+'.ts';
const files={
  base:"export const CODE='ok';export function read(s:string):string {return s;}export function later(){return Date.now();}",
  root:"export {read as invoke,CODE} from './base.js';",
};
function fixture(inputs,roots,known,change){
  const sources=new Map(Object.entries(inputs).map(([n,s])=>[p(n),Buffer.from(s)])),generated=new Map();
  const scalarModules=[];
  for(const [i,[path,items]]of Object.entries(known).entries()){
    const module='m'+i,target='runtime/src/scalar_functions/'+module+'.rs',b=sources.get(p(path));
    const row={path:p(path),gitBlob:createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex'),
      target,module,functions:[],exportedConstants:[]};
    const rs=[];
    for(const [name,kind] of items){if(kind==='function'){rs.push('pub fn f_'+name+'(s:&[u16])->Vec<u16>{s.to_vec()}');row.functions.push({name,exported:true});}
      else {rs.push('pub const C_'+name+': &[u16]=&[111,107];');row.exportedConstants.push({name});}}
    scalarModules.push(row);generated.set(target,rs.join('\n'));
  }
  change?.({sources,generated,scalarModules});
  const eligible=new Set(sources.keys()),candidates=new Set(roots.map(p)),tracked=new Map([...sources.keys()].map(k=>[k,{}]));
  const r=nativeImportModules(sources,{scalarModules},{eligible,candidates,generated,tracked});
  const rows=[...r.modules].map(([path,m])=>({path,target:path+'.rs',...m}));
  return {r,rows,sources,tracked,verify(){return verifyNativeImportBindings(rows,nativeImportSourcePaths(rows).map(path=>({path})),[],
    {read:r=>sources.get(r.path),readTarget:t=>rows.find(r=>r.target===t).rust,tracked});}};
}
const base={base:[['CODE','constant'],['read','function']]};
test('a named re-export closes when an unrequested function body has no module-time effect',()=>{
  const f=fixture(files,['root'],base),row=f.rows[0];
  assert.equal(row.whole,true);
  assert.deepEqual(row.exports.map(x=>[x.name,x.local]),[['invoke','read'],['CODE','CODE']]);
  assert.match(row.rust,/pub use crate::scalar_functions::m0::f_read as f_invoke;/);
  assert.equal(f.verify().publicValues,2);
});
test('module initialization and independent callable bindings retain separate evidence',()=>{
  const f=fixture({...files,root:"import './host.js';"+files.root,host:'openHost();export const alive=true;'},['root'],base),row=f.rows[0];
  assert.equal(row.whole,false);assert.equal(row.initialization.path,p('host'));assert.equal(row.exports.length,2);
  assert.equal(f.verify().edges,2);
});
test('only the lexical value import is counted inside caller bodies',()=>{
  const f=fixture({...files,mixed:"import {read as call} from './base.js';export const NAME='x';export function scoped(call:(a:string)=>string){return call('shadow');}export function real(){return call('source');}"},
    ['mixed'],{...base,mixed:[['NAME','constant']]}),row=f.rows[0];
  assert.deepEqual(row.imports[0].uses.map(x=>[x.owner,x.role]),[['real','call']]);
  assert.deepEqual(row.exports.map(v=>v.name),['NAME']);assert.equal(row.whole,false);
  assert.match(row.rust,/pub\(crate\) mod imports/);assert.equal(f.verify().sites,1);
});
test('a retained missing ESM binding and a cycle cannot become a standalone public module',()=>{
  const missing=fixture({...files,root:"import {MISSING} from './base.js'; export const own=MISSING;"+files.root},['root'],base);
  assert.equal(missing.rows[0].initialization.reason,'missing-or-ambiguous-import');assert.equal(missing.rows[0].whole,false);
  const ring=fixture({...files,base:"import './root.js';"+files.base},['root'],base);
  assert.equal(ring.rows[0].initialization.reason,'module-cycle');
});
test('distinct local bindings with equal values do not collapse into one star export',()=>{
  const f=fixture({...files,a:"import {CODE} from './base.js';export const SAME=CODE;",b:"import {CODE} from './base.js';export const SAME=CODE;",
    root:"export * from './a.js';export * from './b.js';export {read} from './base.js';"},['root'],base);
  assert.deepEqual(f.rows[0].exports.map(e=>e.name),['read']);assert.equal(f.rows[0].whole,false);
});
test('a private or stale Rust owner fails the corresponding source proof',()=>{
  const hidden=fixture(files,['root'],base,({generated})=>{const [k,code]=[...generated][0];generated.set(k,code.replace('pub fn f_read','pub(crate) fn f_read'));});
  assert.deepEqual(hidden.rows[0].exports.map(v=>v.name),['CODE']);assert.equal(hidden.rows[0].whole,false);
  assert.throws(()=>fixture(files,['root'],base,({scalarModules})=>{scalarModules[0].gitBlob='other';}),/Stale native import registry/);
});
test('a newly lowered source function routes back to that same callable through another module',async()=>{
  const {readFileSync}=await import('node:fs');
  const {errorCatalog,harnessPath}=await import('./error-classes.mjs');
  const sources=new Map([[harnessPath,readFileSync(new URL('../upstream/adapters/'+harnessPath,import.meta.url))],
    [p('err'),Buffer.from("export class Fault extends Error {constructor(message:string){super(message);} }")],
    [p('factory'),Buffer.from("import {Fault as F} from './err.js';export function create(message:string){return new F(message);}")],
    [p('api'),Buffer.from("export {create as make} from './factory.js';")]]);
  const generated=new Map(),errorModules=errorCatalog([...sources.keys()],sources,new Map()).modules.map(r=>{
    const b=sources.get(r.path),target='runtime/src/error_classes/'+r.module+'.rs';
    generated.set(target,r.code);return {...r,target,gitBlob:createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex')};
  });
  const actual=nativeImportModules(sources,{errorModules},{eligible:sources,candidates:new Set([p('factory'),p('api')]),generated});
  const factory=actual.modules.get(p('factory')),api=actual.modules.get(p('api'));
  assert.deepEqual(factory.bodies.map(b=>[b.name,b.operation,b.callee]),[['create','return-constructor','F']]);
  assert.match(factory.rust,/imports::f_F\(p_message\)/);
  assert.equal(api.exports[0].registry,'native-import-body');
  assert.equal(api.exports[0].origin,p('factory'));
  assert.match(api.rust,/pub use crate::import_modules::\w+::f_create as f_make;/);
});
