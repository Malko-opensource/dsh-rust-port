import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {nativeTextTables} from './native-text-tables.mjs';
import {nativeTextTableReference,nativeTextTableRustProbe,verifyNativeTextTables} from './native-text-table-parity.mjs';
import {blob} from './native-host-types.mjs';
import {units} from './language.mjs';

const a='src/ordinary.ts';
const declaration=[
  "export const first = { before: 'left', build: (s: string): string => \u0060😀\u0024{s}\u0060 }",
  "export const second = { before: 'right', build: (s: string): string => \u0060[\u0024{s}]\u0060 } satisfies typeof first",
  "export function collect(s?: string): Record<'l' | 'r', string> {",
  '  return s === undefined ? {l:first.before,r:second.before} : {l:first.build(s),r:second.build(s)}',
  '}',
].join('\n');
const run=s=>nativeTextTables(new Map([[a,Buffer.from(s)]]));

test('native text tables link data, callable members, optional branch and fresh return objects',()=>{
  const {modules,files}=run(declaration),row=modules.get(a);
  assert.equal(modules.size,1);assert.ok(row.whole);
  assert.deepEqual(row.tables.map(t=>[t.name,t.public,t.fields.map(f=>f.arity??'data')]),[['first',true,['data',1]],['second',true,['data',1]]]);
  assert.ok(files.get(row.target).includes('pub fn f_collect'));assert.ok(files.get('runtime/src/native_text_tables/mod.rs').includes('get_or_init'));
  const cases=nativeTextTableReference([row],()=>Buffer.from(declaration));
  assert.ok(cases.some(r=>r[2][0]?.[1]?.includes(0xd800)));
  assert.ok(cases.some(r=>r[2]?.[0]==='TypeError'&&String.fromCharCode(...r[2][1])==='first.build is not a function'));
  assert.ok(cases.some(r=>r[2]==='getter'&&r[3].join(',')==='first'));
  assert.ok(cases.some(r=>Array.isArray(r[2])&&r[2].some(e=>Array.isArray(e[1])&&String.fromCharCode(...e[1])==='new second')));
  const probe=nativeTextTableRustProbe([row]);assert.ok(probe.includes('table.define_getter'));assert.ok(probe.includes('same_object'));
  const filesWithInputs=new Map([...files,[row.source,Buffer.from(declaration)]]);
  const m={nativeTextTableModules:[row],nativeTextTableInputs:[{path:a,source:row.source,gitBlob:blob(declaration)}],nativeContracts:[],publicTypeModules:[]};
  assert.equal(verifyNativeTextTables(m,k=>filesWithInputs.get(k)).modules,1);
  assert.throws(()=>verifyNativeTextTables(m,k=>k===row.source?Buffer.from(declaration+' '):filesWithInputs.get(k)),/snapshot/);
  assert.throws(()=>verifyNativeTextTables(m,k=>k===row.target?'// different':filesWithInputs.get(k)),/Rust mismatch/);
});

test('native text tables reject eager code, unresolved types, shadowing, shape drift and effectful expressions',()=>{
  for(const changed of [
    "import './setup.ts';\n"+declaration,
    "import {type Secret} from './setup.ts';\n"+declaration,
    "import type {Unused} from './absent.ts';\n"+declaration,
    "export const alias = first;\n"+declaration,
    declaration+'\nstart()',
    declaration+'\nexport class Added {}',
    declaration+'\nexport type Other = string',
    declaration.replace('Record<','Missing<'),
    declaration.replace('export function collect(s?: string)','export function collect(first?: string)'),
    declaration.replace("before: 'right'","other: 'right'"),
    declaration.replace('first.build(s)','first.build(side(s))'),
    declaration.replace('first.before','first.build(s)'),
    declaration.replace('r:second.before','extra:second.before'),
    declaration.replace('before:','__proto__:'),
    declaration.replace('(s: string): string =>','async (s: string): Promise<string> =>'),
    declaration.replace('s === undefined','undefined === s'),
    declaration.replace('satisfies typeof first','satisfies typeof unknownTable'),
  ])assert.equal(run(changed).modules.size,0,changed);
});

test('native text table published sources replay all committed Rust bytes and finite dictionary keys',()=>{
  const index=JSON.parse(readFileSync(new URL('../upstream/translated.json',import.meta.url)));
  const paths=['packages/experimental/auto-review/src/locales.ts','packages/sandbox/sandbox/src/locales.ts','packages/mcp/mcp-account/src/locales.ts'];
  const dep='packages/util/package-manifest/',keyPath=paths[2];
  const read=p=>readFileSync(new URL('../'+p,import.meta.url)),source=p=>read('upstream/native-text-tables/'+p);
  const tracked=new Map(JSON.parse(read('inventory/all-files.json')).files.map(row=>[row.path,row]));
  assert.deepEqual(verifyNativeTextTables(index,read,tracked),{modules:3,functions:3});
  assert.equal(read('runtime/examples/native_text_tables.rs').toString(),nativeTextTableRustProbe(index.nativeTextTableModules));
  const stale=structuredClone(index.nativeTextTableModules);
  const method=stale.flatMap(r=>r.functions.flatMap(f=>[...f.yes,...f.no??[]])).find(field=>field.arguments);
  assert.ok(method.spelling);delete method.spelling;
  assert.throws(()=>verifyNativeTextTables({...index,nativeTextTableModules:stale},read,tracked),/proof mismatch/);
  const all=[...paths,...['package.json','src/index.ts','src/types.ts'].map(p=>dep+p)],sources=new Map(all.map(p=>[p,source(p)]));
  const packages=new Map(),pkg=JSON.parse(sources.get(dep+'package.json'));packages.set(pkg.name,{root:dep.slice(0,-1),exports:pkg.exports});
  const rustSources=new Map([...index.nativeContracts,...index.publicTypeModules].filter(r=>sources.has(r.path)).map(r=>[r.target,read(r.target)]));
  const {modules,files}=nativeTextTables(sources,{eligible:new Set(paths),packages,registries:index,rustSources});
  assert.equal(modules.size,3);assert.equal(modules.get(keyPath).types[0].keys.length,24);
  assert.equal([...modules.values()].flatMap(r=>r.tables.flatMap(t=>t.fields.filter(f=>f.arity!==undefined))).length,16);
  for(const [target,code] of files)assert.equal(read(target).toString(),code,target);
  const weakened=new Map(sources);weakened.set(dep+'src/types.ts',Buffer.from(sources.get(dep+'src/types.ts').toString().replace('readonly en: string; readonly [locale: string]: string','readonly en: boolean; readonly [locale: string]: string')));
  assert.ok(!nativeTextTables(weakened,{eligible:new Set(paths),packages,registries:index,rustSources}).modules.has(keyPath));
  assert.ok(!nativeTextTables(sources,{eligible:new Set(paths),packages:new Map(),registries:index,rustSources}).modules.has(keyPath));
  assert.deepEqual(units('\ud800'),[0xd800]);
});
