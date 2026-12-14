import assert from 'node:assert/strict';
import test from 'node:test';
import {compile} from 'svelte/compiler';
import ts from 'typescript';
import {svgComponent} from './svg-component.mjs';

const component = `export function Badge({ edge = 18, label }: Measurements) {
  return <svg width={edge} className={label}><circle r={edge} /></svg>;
}`;
const members = '{ readonly edge?: number | undefined; label?: string | undefined }';

for (const kind of ['interface', 'type']) {
  for (const visibility of ['', 'export ']) {
    test('closed SVG props preserve '+(visibility?'public':'private')+' '+kind+' bindings', () => {
      const type = visibility+kind+' Measurements '+(kind==='type'?'= ':'')+members;
      // A type declaration has no initialization order relative to the function.
      const {name,code} = svgComponent('unrelated/path/Badge.tsx', component+'\n'+type);
      assert.equal(name, 'Badge');
      compile(code, {filename:'Badge.svelte', generate:'client'});
      const declaration = code.match(/<script module lang="ts">([\s\S]+?)<\/script>/)?.[1];
      assert.ok(declaration);
      const tree = ts.createSourceFile('props.ts',declaration,ts.ScriptTarget.Latest,true);
      assert.equal(tree.parseDiagnostics.length,0);
      assert.equal(tree.statements.length,1);
      const node = tree.statements[0];
      assert.equal(node.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)??false,Boolean(visibility));
      assert.equal(ts.isInterfaceDeclaration(node),kind==='interface');
      assert.match(declaration,/readonly edge\?: number \| undefined/);
      assert.match(code,/let \{ edge = 18, label \}: Measurements = \$props\(\)/);
      assert.match(code,/<svg width=\{edge\} class=\{label\}>/);
    });
  }
}

test('unresolved, open, merged, non-scalar and runtime shapes stay in the worklist', () => {
  for (const declaration of [
    "import type { Measurements } from './elsewhere';",
    'interface Measurements extends Other '+members,
    'interface Measurements<T = number> '+members,
    'interface Measurements '+members+'\ninterface Measurements { other: string }',
    'interface Ignored '+members,
    'interface Measurements { [key: string]: string }',
    'interface Measurements { edge(): number; label: string }',
    'interface Measurements { edge: { value: number }; label: string }',
    'type Measurements = Other;',
    'type Measurements = {edge: number} & {label: string};',
    'type Measurements = {edge: number} | {label: string};',
    'declare interface Measurements '+members,
    'const Measurements = {edge: 10, label: "hi"};',
    'interface Measurements '+members+'\nexport const extra = 2;',
  ]) assert.throws(()=>svgComponent('Any.tsx',declaration+'\n'+component),undefined,declaration);
});
