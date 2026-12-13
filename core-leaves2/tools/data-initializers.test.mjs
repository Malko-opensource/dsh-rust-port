import test from 'node:test';
import assert from 'node:assert/strict';
import {dataInitializers} from './data-module.mjs';
import {initializerReferences} from './reference-values.mjs';

test('object and array initializer translation preserves source positions and skips effectful siblings',()=>{
  const path='module.ts';
  const src=`import {late} from './runtime';
    export const A = {b:[-0,'\\uD800',3*4], '2':null, '1':false, b:[1 / 0]} as const, B = call();
    const privateValue = [true, {active:false}] satisfies unknown[];
    export const external = {value:late}, sparse = [,1], getters = {get x(){return 2}};
    export const prototype = {__proto__:null}, computed = {['x']:1};
  `;
  const result=dataInitializers(path,src);
  assert.deepEqual(result.items.map(i=>[i.name,i.exported]),[['A',true],['privateValue',false]]);
  assert.match(result.code,/D::Units\(&\[55296\]\)/);
  assert.match(result.code,/0x8000000000000000/);
  const rows=[{path,items:result.items}];
  const expected=initializerReferences(rows,()=>src)[path];
  assert.deepEqual(expected[0],[ 'A',{object:[
    [[49],false], [[50],null], [[98],{array:[{number:'7ff0000000000000'}]}],
  ]}]);
  assert.deepEqual(expected[1],['privateValue',{array:[true,{object:[[[97,99,116,105,118,101],false]]}]}]);
  assert.throws(()=>initializerReferences(rows,()=>src.replace('import',' export {}; import')),/Unproven initializer/);
});
