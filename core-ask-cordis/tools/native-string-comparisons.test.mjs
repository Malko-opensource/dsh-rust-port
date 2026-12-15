import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {lookupProbe,nativeStringLookups} from './native-string-lookups.mjs';
import {stringLookupCases} from './native-string-lookups-reference.mjs';

const path='packages/boot/app-boot/src/comparison-fixture.ts';
function compile(source){
  const bytes=Buffer.from(source);
  const blob=createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
  return nativeStringLookups(new Map([[path,bytes]]),new Map([[path,{blob}]]));
}
test('same lexical string predicates preserve strict comparisons and short circuit for arbitrary JS values',()=>{
  const source=String.raw`export function positive(k:unknown) {return ("\ud800"===k || (k as string)==='x' || k==='x');}
    export const negative=(k:unknown)=>k!=='' && 'x'!==k;
    export function other(k:unknown, optional:boolean){if(optional) { const k='inner'; return k==='inner'||k==='deep'; } return false;}`;
  const result=compile(source);
  assert.deepEqual(result.coverage,{modules:1,tables:3,reads:3,comparisonReads:3});
  const [row]=result.rows;
  const [positive,negative,inner]=row.tables;
  assert.equal(positive.callable.name,'positive');
  assert.match(result.files.get(row.target),/pub use self::compare_at_\d+ as predicate_positive;/);
  assert.equal(negative.callable.parameter,'k');
  assert.equal(inner.callable,undefined);
  assert.equal(positive.entries.length,2);
  assert.equal(source.slice(...inner.reads[0].argument),'k');
  assert.match(result.files.get(row.target),/!MEMBERS\.contains\(key\)/);
  const probe=lookupProbe(result.rows);
  for(const t of row.tables)assert(probe.includes(row.module+'::'+t.symbol+'(key)'));
  const oracle=stringLookupCases(result.rows,()=>source);
  for(const [table,value]of [[positive,false],[negative,true]]){
    const nonstrings=oracle.cases.flatMap((q,i)=>q.owner===path+'#'+table.name&&q.key===null?[oracle.expected[i][0]]:[]);
    assert.deepEqual(nonstrings,Array(6).fill(value));
  }
  const lone=oracle.cases.findIndex(q=>q.owner===path+'#'+positive.name&&q.key?.[0]===55296);
  assert.deepEqual(oracle.expected[lone],[true,null]);
  const tampered=structuredClone(row);tampered.tables[0].reads[0].argument[1]--;
  assert.throws(()=>stringLookupCases([tampered],()=>source));
});
test('getters, ambient globals, namespace properties, imports and changing operands are excluded',()=>{
  const source=`import {external} from 'external';
    declare const ambient:string;
    export const b=ambient==='x'||ambient==='y', c=external!=='x'&&external!=='y';
    export function test(a:{tag:string}, other:string) {
      return [a.tag==='x'||a.tag==='y', unknownName==='x'||unknownName==='y',
        other==='x'||other=='y', other==='x'||a.tag==='y', read()==='x'||read()==='y'];
    }
    namespace N { export let code=''; export const match=code==='x'||code==='y'; }`;
  assert.equal(compile(source).coverage.tables,0);
});
test('a projected expression is a complete predicate body only for one plain parameter',()=>{
  for(const source of [
    "export const f=async(k:string)=>k==='p'||k==='q';",
    "export const f=(k=effect())=>k==='p'||k==='q';",
    "export const f=(k:string,other:string)=>k==='p'||k==='q';",
    "export const f=(k:string)=>{log();return k==='p'||k==='q'};",
    "const k='x'; export const f=(x:string)=>k==='p'||k==='q';"
  ]){
    const [row]=compile(source).rows;
    assert.equal(row.tables[0].callable,undefined,source);
  }
});
test('replay boot, keyboard and update predicates from their pinned adapter inputs',()=>{
  const paths=['packages/boot/app-boot/src/package-meta.ts','apps/desktop/src/keyboard.ts','apps/desktop/src/mandatory-update-window.ts'];
  const inventory=JSON.parse(readFileSync(new URL('../inventory/all-files.json',import.meta.url),'utf8'));
  const tracked=new Map(inventory.files.filter(r=>paths.includes(r.path)).map(r=>[r.path,r]));
  const sources=new Map(paths.map(p=>[p,readFileSync(new URL('../upstream/adapters/'+p,import.meta.url))]));
  const result=nativeStringLookups(sources,tracked);
  const predicates=result.rows.map(r=>({...r,tables:r.tables.filter(t=>t.comparison)}));
  assert.deepEqual(predicates.map(r=>r.tables.length),[1,2,1]);
  const original=stringLookupCases(predicates,r=>sources.get(r.path));
  assert(original.expected.some(([v])=>v)&&original.expected.some(([v])=>!v));
});
