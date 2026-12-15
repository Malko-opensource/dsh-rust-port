import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {errorCatalog,harnessPath} from './error-classes.mjs';
import {nativeImportModules} from './native-import-modules.mjs';
import {nativeImportSourcePaths,verifyNativeImportBindings} from './reference-native-imports.mjs';

test('imported constructors receive cooked UTF-16 in source order under the original module initialization contract',()=>{
  const client='test/src/client.ts',owner='test/src/error.ts';
  const factory=[
    "import {Fault as F} from './error.js';",
    "start();",
    'export function fail(tag:string, detail:string) { throw new F(`\\uD800${tag}` + (`/${detail}` + tag)); }',
    'export function numeric(n:number) { return new F(`id ${n}`); }',
    'export function unknownValue(x:unknown) { return new F(`id ${x as string}`); }',
    'export function read(x:{detail:string}) { return new F(`bad ${x.detail}`); }',
    'export function call(x:string) { return new F(`bad ${x.trim()}`); }',
    'export function shadow(F:typeof Error,x:string) { return new F(`bad ${x}`); }',
    'export function defaulted(x:string=makeDefault()) { return new F(`bad ${x}`); }',
    'export function addition(n:number,x:string) { return new F((n + 1) + x); }',
    'export function optional(x?:string) { return new F(`bad ${x}`); }',
  ].join('\n');
  const sources=new Map([[client,Buffer.from(factory)],[owner,Buffer.from('export class Fault extends Error { constructor(message:string){ super(message); } }')],
    [harnessPath,readFileSync(new URL('../upstream/adapters/'+harnessPath,import.meta.url))]]);
  const generated=new Map(),errorModules=errorCatalog([...sources.keys()],sources,new Map()).modules.map(r=>{
    const bytes=sources.get(r.path),target='runtime/src/error_classes/'+r.module+'.rs';generated.set(target,r.code);
    return {...r,target,gitBlob:createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex')};
  });
  const {modules}=nativeImportModules(sources,{errorModules},{eligible:sources,candidates:new Set([client]),generated});
  const row={...modules.get(client),path:client,target:'fixture.rs'};
  assert.deepEqual(row.bodies.map(b=>[b.name,b.operation]),[['fail','throw-constructor']]);
  assert.deepEqual(row.bodies[0].textArguments,[{index:0,parts:[{text:'\ud800'},{parameter:'tag'},{text:'/'},{parameter:'detail'},{parameter:'tag'}]}]);
  assert.equal(row.whole,false);assert.equal(row.initialization.ready,false);
  assert.match(row.rust,/Err\(imports::f_F\(&crate::wire::WireText\(\[\[55296\]\.as_slice\(\), p_tag\.0\.as_slice\(\), \[47\]\.as_slice\(\), p_detail\.0\.as_slice\(\), p_tag\.0\.as_slice\(\)\]\.concat\(\)\)\)\)/);
  const verify=(rust)=>verifyNativeImportBindings([row],nativeImportSourcePaths([row]).map(path=>({path})),[],{
    read:r=>sources.get(r.path),readTarget:()=>rust,tracked:sources});
  assert.equal(verify(row.rust).bodies,1);
  assert.throws(()=>verify(row.rust.replace('[55296]','[65533]')),/constructor argument order/);
  delete row.bodies[0].textArguments;
  assert.throws(()=>verify(row.rust),/constructor text witness/);
});
