import {test} from 'node:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {lookupProbe,nativeStringLookups} from './native-string-lookups.mjs';
import {stringLookupCases} from './native-string-lookups-reference.mjs';

const path='packages/boot/app-boot/src/fixture.ts';
function compile(code){
  const bytes=Buffer.from(code);
  const blob=createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
  return nativeStringLookups(new Map([[path,bytes]]),new Map([[path,{blob}]]));
}
test('private literal lookups preserve JS string keys, duplicates and method semantics',()=>{
  const code=String.raw`const tags=new Map([['x','first'],['x','last'],['\ud800','\0']]);
    const names=new Set(['', 'north']); const languages=['ja','en'] as const;
    export function look(k:any){return [tags.has(k),tags.get(k),names.has(k),languages.includes(k)];}`;
  const result=compile(code);
  assert.deepEqual(result.coverage,{modules:1,tables:3,reads:4});
  assert.deepEqual(result.rows[0].tables[0].entries,[['x','last'],['\ud800','\0']]);
  const script=stringLookupCases(result.rows,()=>code);
  assert.deepEqual(script.expected[0],[true,[108,97,115,116]]);
  assert.deepEqual(script.expected[1],[true,[0]]);
  assert(script.cases.some(q=>q.key===null));
  assert.match(result.files.get(result.rows[0].target),/55296/);
});
test('mutation, exports, aliases, shadowed constructors and dynamic references cannot own a native table',()=>{
  const base="const tags=new Set(['x']); export const read=(key:string)=>tags.has(key);";
  for(const tail of ["tags.add('y');","export {tags as values};","const exposed={tags};","const copy=tags;",'eval("tags");',
    'export const measure=tags.size;','export default tags;','const Set=someClass;']){
    assert.equal(compile(base+tail).coverage.tables,0,tail);
  }
  assert.equal(compile(base+"function f(tags:any){tags.add('x')}").coverage.tables,1);
  assert.equal(compile("const arr=['x']; export const x=arr.includes('x',1)").coverage.tables,0);
});

test('anonymous includes calls own their source positions and accept evaluated UTF-16 keys',()=>{
  const code=String.raw`export function test(next:()=>unknown){
    const first=(['\ud800','a','a'] as const).includes(next() as never);
    return [first,[].includes(next() as never), [("x" as const), ''].includes(next() as string)];
  }`;
  const result=compile(code), [row]=result.rows;
  assert.deepEqual(result.coverage,{modules:1,tables:3,reads:3,inlineReads:3});
  for(const t of row.tables){
    assert.equal(t.inline,true);
    const [read]=t.reads;
    assert.match(code.slice(...read.range),/\.includes\(next/);
    assert.match(code.slice(...read.argument),/^next\(\) as /);
    assert.match(result.files.get(row.target),new RegExp('pub fn '+t.symbol+'\\('));
  }
  const reference=stringLookupCases([row],()=>code);
  const values=(i)=>reference.cases.flatMap((q,j)=>q.owner===path+'#'+row.tables[i].name?[[q.key,reference.expected[j]]]:[]);
  assert.deepEqual(values(0).find(([key])=>key?.[0]===55296)[1],[true,null]);
  assert.deepEqual(values(0).find(([key])=>key===null)[1],[false,null]);
  assert(values(1).every(([,r])=>r[0]===false));
  assert.deepEqual(values(2).find(([key])=>key?.length===0)[1],[true,null]);
  const tampered=structuredClone(row);
  tampered.tables[0].reads[0].argument[1]--;
  assert.throws(()=>stringLookupCases([tampered],()=>code));
});
test('dynamic or sparse receivers, offsets, method replacement and optional calls stay pending',()=>{
  const code=`export function read(v:string,...args:string[]){
    return [ ['a',v].includes(v), ['a',,].includes(v), [...args].includes(v), ['a'].includes(v,1),
      ['a']?.includes(v), ['a'].includes?.(v), ['a'].includes(...args), [1].includes(1) ];
  }`;
  assert.equal(compile(code).coverage.reads,0);
  assert.equal(compile("Array.prototype.includes=()=>true;export const read=(x:string)=>['x'].includes(x)").coverage.reads,0);
});

test('pinned boot and desktop source reproduce the original call and argument spans',()=>{
  const expected=new Map([
    ['packages/boot/app-boot/src/compatibility-preflight.ts',['String((error as NodeJS.ErrnoException).code)','extname(config.path)']],
    ['packages/boot/app-boot/src/plugin-compatibility.ts',['range']],
    ['apps/desktop/src/mandatory-update-window.ts',['action','action']],
  ]);
  const inventory=JSON.parse(readFileSync(new URL('../inventory/all-files.json',import.meta.url),'utf8'));
  const tracked=new Map(inventory.files.filter(r=>expected.has(r.path)).map(r=>[r.path,r]));
  const sources=new Map([...expected.keys()].map(p=>[p,readFileSync(new URL('../upstream/adapters/'+p,import.meta.url))]));
  const result=nativeStringLookups(sources,tracked);
  const probe=lookupProbe(result.rows);
  assert.equal(result.coverage.inlineReads,5);
  for(const r of result.rows){
    const functions=r.tables.filter(t=>t.inline);
    const source=sources.get(r.path).toString('utf8');
    assert.deepEqual(functions.map(t=>source.slice(...t.reads[0].argument)),expected.get(r.path));
    for(const t of functions)assert(probe.includes(r.module+'::'+t.symbol+'(key)'));
  }
  const reference=stringLookupCases(result.rows,r=>sources.get(r.path));
  assert(reference.expected.some(([found])=>found));
  assert(reference.expected.some(([found])=>!found));
});
