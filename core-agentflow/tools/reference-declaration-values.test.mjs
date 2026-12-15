import assert from 'node:assert/strict';
import test from 'node:test';
import { compareDeclarationValues, declarationReference, declarationReferenceSource, declarationValueProbe } from './reference-declaration-values.mjs';

const source = [
  'import { runtime } from "./not-mounted.ts";',
  'export { late as alias, late as secondAlias };',
  'const __reference_default = 3, unused = runtime();',
  'const factor = 2; const late: number = __reference_default * factor;',
  'export const text = "\\ud800\\x00"; export const zero = -0, nan = 0 / 0, large = 1e999;',
  'export const unset = false; export default (late === 6) as boolean;',
  'export const unrelated = runtime();',
].join('\n');
const items = ['alias','secondAlias','text','zero','nan','large','unset','default'];
const row = {
  path:'packages/sample/src/values.ts', module:'v_sample',
  // Stale dependencies and local names deliberately contradict the original.
  exports:items.map(name => ({ name, rust:'C_'+name, local:'unused', dependencies:['unrelated'] })),
};
const bits = ['4018000000000000','4018000000000000',[0xd800,0],'8000000000000000','nan','7ff0000000000000',false,true];
const actual = items.map((name,i) => [row.path,name,bits[i]]);

test('declaration oracle reads original source bindings, earlier constants and primitive values', async () => {
  assert.deepEqual(declarationReference(row.path,source,items),bits);
  const code = declarationReferenceSource(row.path,source,items);
  assert.doesNotMatch(code,/runtime|unused|not-mounted|unrelated/);
  assert.deepEqual(await compareDeclarationValues([row], () => actual, () => Buffer.from(source)),
    { modules:1, declarations:8 });
  const changed = source.replace('factor = 2', 'factor = 3');
  await assert.rejects(compareDeclarationValues([row], () => actual, () => changed), /declaration mismatch.*alias/);
  await assert.rejects(compareDeclarationValues([row], () => actual.slice(1), () => source), /count differs/);
  await assert.rejects(compareDeclarationValues([row], () => actual.map(v => [v[0],'wrong',v[2]]), () => source), /mismatch/);
});

test('oracle rejects imports, calls, mutable or later operands, ambiguous exports and unknown names without evaluating them', () => {
  for (const invalid of [
    'export const x = sideEffect();', 'const a=1;export const x=globalThis[a];',
    'let n=1; export const x=n;', 'export const x=after; const after=2;',
    'export {a as x} from "./dep.ts";', 'export const a=2; export {type a as x};',
    'const p=2;const p=3;export {p as x};', 'const p=2;export {p as x,p as x};',
    'const p=2;export {p};', 'export const x = "unterminated',
  ]) assert.throws(() => declarationReference('unsafe.ts',invalid,['x']));
  assert.deepEqual(declarationReference('own.ts',
    'export {a as "__proto__"}; const a = "ok"; export default a;', ['__proto__','default']), [[111,107],[111,107]]);
});

test('Rust probe type dispatch uses compiled symbols and validates generated source identifiers', () => {
  const output = declarationValueProbe([row]);
  assert.match(output,/impl Primitive for \&\[u16\]/);
  assert.match(output,/impl Primitive for f64/);
  for (const item of row.exports) assert.ok(output.includes('source::'+item.rust+')'));
  assert.throws(() => declarationValueProbe([row,row]), /duplicate partial scalar module/);
  assert.throws(() => declarationValueProbe([{...row,module:'wrong::path'}]), /invalid/);
  assert.throws(() => declarationValueProbe([{...row,exports:[row.exports[0],row.exports[0]]}]), /duplicate export/);
});

