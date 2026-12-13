import assert from 'node:assert/strict';
import {posix} from 'node:path';
import test from 'node:test';
import {uiScalarLinks} from './ui-scalar-links.mjs';

test('component scalar imports require a concrete retained immutable browser binding',()=>{
  const sources=new Map(Object.entries({
    'src/a.ts':'export const width=4; export let active=true; export const later=calculate();',
    'src/b.ts':"export {width} from './a.ts'; export {active,later} from './a.ts';",
    'src/c.ts':"export * from './b.ts';",
    'src/d.ts':"export * from './c.ts'; export * from './a.ts';",
    'src/e.ts':"export * from './a.ts'; export const {width}=get();",
  }));
  const lookup=uiScalarLinks(sources,new Map([['src/a.ts','app/a.ts']]),(path,spec)=>posix.join(posix.dirname(path),spec));
  assert.equal(lookup('src/view.tsx','./c.ts','width'),'app/a.ts');
  for (const [file,name] of [['d','width'],['e','width'],['c','later'],['c','active'],['c','unknown']])
    assert.equal(lookup('src/view.tsx','./'+file+'.ts',name),undefined);
});
