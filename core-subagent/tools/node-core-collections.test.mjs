import assert from 'node:assert/strict';
import test from 'node:test';
import ts from 'typescript';
import {compileCollections,attachCollections,collectionReexports} from './node-core-collections.mjs';
import {collectionReference,collectionProbe} from './node-core-collection-parity.mjs';
const source=`export const NAMES:ReadonlySet<string>=new Set(['a','b','a','\\uD800']);export const ORDER:readonly string[]=['a','a','b'];`;
const declaration='export declare const NAMES:ReadonlySet<string>;export declare const ORDER:readonly string[];';
const tree=(s,p='tables.ts')=>ts.createSourceFile(p,s,99,true);
test('ordered sets and arrays retain separate JS equality, duplicate and iteration rules across compiled reexport bindings',()=>{
  const row=compileCollections(tree(source),declaration);assert(row.whole);
  Object.assign(row,{collectionDeclaration:declaration,path:'tables.ts',module:'sample'});
  const barrel=tree('export { NAMES as visible, ORDER } from "./tables.js";','index.js');
  row.consumers=collectionReexports(barrel.statements[0],barrel,'index.ts',row);
  attachCollections(row);assert.deepEqual(row.consumers.map(s=>s.local),['visible','ORDER']);
  const results=collectionReference(row,source);
  assert.deepEqual(results[0][3],{values:[[97],[98],[55296]],first:[97],tail:[[55296],[65]],done:true,seen:[[55296],[65],[66]],has:true,size:3});
  assert.deepEqual(results[1][3],{values:[[97],[97],[98]],length:3});
  assert(collectionProbe(row).join('\n').includes(row.consumers[1].symbol));
});
test('unknown collection surfaces, private code, value imports, shadowed constructors and spreads stay open',()=>{
  for(const code of [source+' const hidden=work()',source+' export type E = string;',source.replace('new Set','new Other'),
      source.replace("'b','a'","...items,'a'"),"import 'effect';"+source,source.replace("ReadonlySet<string>","Set<string>")])
    assert.equal(compileCollections(tree(code),declaration),undefined);
  assert.equal(compileCollections(tree(source),declaration.replace('readonly string[]','ReadonlySet<string>')),undefined);
});
