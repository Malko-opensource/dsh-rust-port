import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {elementReturnDeclarations,viewElementHelper} from './view-return-types.mjs';

test('only real Svelte element constructor results lower a JSX function declaration',()=>{
  const input='export declare function View(n: number): import("react").JSX.Element;';
  const target='app/src/markdown/generated/View.js', helper=readFileSync(viewElementHelper);
  const pre='import {element as make} from "../elements.svelte.js";';
  const convert=code=>elementReturnDeclarations(input,target,pre+code,helper);
  const view=convert('export function View(n){if(n)return make("aside",{});return make("section",{});}');
  assert.deepEqual(view.proof.functions,['View']);
  assert.match(view.declaration,/type: "aside" \| "section"/);
  assert.ok(!view.declaration.includes('react'));
  assert.equal(convert('export function View(n){if(n)return 1;return make("section",{});}'),undefined);
  assert.equal(convert('export function View(n){if(n)return make("section",{});}'),undefined);
  assert.equal(convert('export function View({make}){return make("section",{});}'),undefined);
  assert.equal(convert('export function View(n){const {make}=n;return make("section",{});}'),undefined);
  assert.equal(convert('export function View(make){return make("section",{});}'),undefined);
});
