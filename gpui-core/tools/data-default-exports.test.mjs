import assert from 'node:assert/strict';
import test from 'node:test';
import {dataGraph} from './data-module.mjs';

test('default value is initialized in source order and shared by default imports, public aliases, and the normal realm',()=>{
  const src=new Map([
    ['pkg/data.ts','const member = {s:"\\uD800"}; export default {member, pair:[member,member]}; export {member};'],
    ['pkg/use.ts','import value, {member} from "./data.ts"; export const pair=[member,value]; export {default as alias} from "./data.ts";'],
  ]);
  const graph=dataGraph(src),data=graph.get('pkg/data.ts'),use=graph.get('pkg/use.ts');
  assert.deepEqual(data.exports,['default','member']);assert.deepEqual(use.exports,['pair','alias']);
  assert.match(data.code,/\("default", true, true, D::Object/);
  assert.match(data.code,/realm\.load\("pkg\/data.ts"\).*\["default"\]\.clone\(\)/);
  assert.match(use.code,/D::External\("pkg\/data.ts", "default"\)/);
  assert.match(data.code,/D::Units\(&\[55296\]\)/);
});
test('a default expression cannot bypass effects, temporal dead zones, ESM cycles, or duplicate exports',()=>{
  for(const s of ['export default later; const later={};','const x=1; export default x; export {x as default};',
    'export default {read: effect()};','export default function f(){}','export = 2;','export default {...unknown};']){
    assert.equal(dataGraph(new Map([['a.ts',s]])).size,0,s);
  }
  assert.equal(dataGraph(new Map([['a.ts','import x from "./b.ts"; export default x;'],['b.ts','import x from "./a.ts"; export default x;']])).size,0);
});
