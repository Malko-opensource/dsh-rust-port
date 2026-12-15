import assert from 'node:assert/strict';
import test from 'node:test';
import {scalarExports} from './scalar-exports.mjs';

test('immutable bindings forward through named imports, copies, and reexports',()=>{
  const sources = new Map(Object.entries({
    'src/a.ts':'export const base = 5;',
    'src/b.ts':"export {base as renamed} from './a.js';",
    'src/c.ts':"import {renamed as value} from './b.ts'; export const copy = value; export {value as same};",
    'src/no.ts':"import type {base} from './a.ts'; export {type base};",
    'src/mutable.ts':"import {base} from './a'; export let copy = base; export const changed=base+1;",
    'src/x.ts':"export {cycle} from './y';",
    'src/y.ts':"export {cycle} from './x';",
    'src/dup.ts':"export {base as clash} from './a'; export {other as clash} from './z';",
  }));
  const origin = {rust:'crate::native::C_base',type:'number'};
  const known = new Map([['src/a.ts',new Map([['base',origin]])]]);
  const result = scalarExports(sources,known);
  assert.deepEqual([...result.keys()],['src/b.ts','src/c.ts']);
  assert.deepEqual(result.get('src/c.ts'),['copy','same'].map(name=>({name,owner:'src/a.ts',original:'base',...origin})));
  const tracked = new Set([...sources.keys(),'src/a.js']);
  assert.equal(scalarExports(sources,known,tracked).size,0);
});
