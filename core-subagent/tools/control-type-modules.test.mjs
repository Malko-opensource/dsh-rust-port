import assert from 'node:assert/strict';
import test from 'node:test';
import {controlTypeModule} from './control-type-modules.mjs';

test('named direct imports and type declarations expose the same public Svelte component',()=>{
  const path='pkg/Box.tsx',target='app/src/Box.svelte',owners=new Map([['Box',path]]);
  const src='export type BoxProps = { text:string }; export function Box(p:BoxProps){return <div>{p.text}</div>;}';
  const component='<script module lang="ts">export type BoxProps = { text:string };</script><div></div>';
  const m=controlTypeModule(path,src,target,component,owners);
  assert.match(m.files.get(m.componentTypes),/Component<BoxProps>/);
  assert.match(m.files.get(m.target),/default as Box/);
  assert.ok(m.files.get(m.declarationTarget).startsWith(m.files.get(m.target)));
  assert.equal(controlTypeModule(path,src+'export const sibling=2;',target,component,owners),undefined);
  assert.equal(controlTypeModule(path,src,target,component.replace('BoxProps','Other'),owners),undefined);
  assert.equal(controlTypeModule(path,src,target,component,new Map()),undefined);
});
