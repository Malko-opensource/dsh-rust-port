import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {test} from 'node:test';
import ts from 'typescript';
import {compile} from 'svelte/compiler';
import {browserDeclarations} from '../../../tools/browser-declarations.mjs';
import * as policy from './trajectory-viewport.js';

const root = new URL('../../../', import.meta.url);
const read = path => readFileSync(new URL(path, root), 'utf8');
const path = 'packages/client/ui-trajectory/src/client/TrajectoryTable.tsx';
const source = read('upstream/adapters/' + path);
const ast = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);

test('trajectory viewport uses the pinned table thresholds and the original core package', () => {
  const sha = createHash('sha1').update('blob ' + Buffer.byteLength(source) + '\0').update(source).digest('hex');
  assert.equal(sha, 'b3a97ab814d6ca1f60f344a36bbbd07dbb407eaf');
  for (const [name, value] of Object.entries(policy).filter(([, value]) => typeof value === 'number')) {
    const decl = ast.statements.filter(ts.isVariableStatement).flatMap(node => [...node.declarationList.declarations])
      .find(node => node.name.getText(ast) === name);
    assert.ok(decl && ts.isNumericLiteral(decl.initializer), name);
    assert.equal(Number(decl.initializer.text), value, name);
  }
  const core = JSON.parse(read('package-lock.json')).packages['node_modules/@tanstack/virtual-core'];
  assert.equal(core.version, '3.17.8');
  assert.equal(core.integrity, 'sha512-BfEvehNpOT75r5Ksc5xW6NZuXujTfb7nlSEyVu4XHG3gdxNg1KqXruWbDewXOUaUYIo4oRbSfkjIajz4MAT8tA==');
});

test('content-only changes preserve measurement identity and changed estimates invalidate it', () => {
  const structure = policy.stableStructure();
  const rows = [{key:'a',height:30,entries:[{text:'initial'}]}, {key:'b',height:20,entries:[]}];
  const before = structure(rows);
  assert.equal(structure([{...rows[0], entries:[{text:'streamed'}]}, rows[1]]), before);
  const after = structure([rows[0], {...rows[1], height:30}]);
  assert.notEqual(before, after);
  assert.deepEqual(before.map(row => row.key), after.map(row => row.key));
  const duplicate = structure([rows[0], rows[0]]);
  assert.notEqual(duplicate[0].key, duplicate[1].key);
});

test('the viewport compiles for both Svelte render targets with the real record grouping import', () => {
  const filename = 'app/src/transcript-feedback/TrajectoryViewport.svelte';
  for (const generate of ['client','server']) {
    const {js, warnings} = compile(read(filename), {filename,generate});
    assert.deepEqual(warnings, []);
    assert.match(js.code, /from ['"]@tanstack\/virtual-core['"]/);
    assert.match(js.code, /trajectory-virtual-rows\.js['"]/);
  }
});

test('resident pagination declarations replay from the pinned TrajectoryView', () => {
  const view = 'packages/client/ui-trajectory/src/client/TrajectoryView.tsx';
  const original = read('upstream/adapters/' + view);
  assert.equal(createHash('sha1').update('blob ' + Buffer.byteLength(original) + '\0').update(original).digest('hex'),
    'a181062c62563e50325ed7d931ee8e1ce9c483ce');
  const tree = ts.createSourceFile(view, original, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const target = 'app/src/transcript-feedback/trajectory-resident-page.js';
  const declarations = ['HISTORY_PAGE_NODES', 'containsCall', 'lastCellIndex', 'timelineBlock', 'partialStructureSignature'];
  assert.equal(browserDeclarations(tree, {target, declarations, exports:declarations}), read(target));
});
