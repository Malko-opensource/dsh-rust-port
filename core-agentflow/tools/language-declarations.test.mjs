import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import ts from 'typescript';
import { parseModule, partialScalarDeclarations, renderRust, units } from './language.mjs';

const flag = 'export const F = true;';
const parse = (pre, options) => parseModule('input.ts', (pre ? pre + ';\n' : '') + flag, options);
const partial = (source, options) => partialScalarDeclarations('input.ts', source, options);
const js = (source, verbatimModuleSyntax = false) => ts.transpileModule(source, {
  compilerOptions: { module:ts.ModuleKind.ESNext, target:ts.ScriptTarget.ESNext, verbatimModuleSyntax },
}).outputText;
function requests(code) {
  const file = ts.createSourceFile('input.mjs', code, ts.ScriptTarget.Latest);
  return file.statements.filter(node => ts.isImportDeclaration(node) || ts.isExportDeclaration(node) && node.moduleSpecifier);
}

test('explicit type clauses disappear, and element-only erasure follows TypeScript emit mode', () => {
  for (const verbatimModuleSyntax of [true, false]) {
    const option = { verbatimModuleSyntax };
    for (const s of [
      'import type T from "./dep.ts"', 'import type * as T from "./dep.ts"',
      'import type {T as U} from "./dep.ts"', 'import type Alias = require("./dep.cjs")',
      'export type * from "./dep.ts"', 'export type * as T from "./dep.ts"',
      'export type {T as U} from "./dep.ts"', 'type T = string; export {type T as U}', 'export {}',
    ]) {
      assert.deepEqual(requests(js(s + ';' + flag, verbatimModuleSyntax)), []);
      assert.equal(renderRust(parse(s, option)), renderRust(parse('', option)));
    }
    for (const s of [
      'import {type T, type U as A} from "./dep.ts"',
      'export {type T, type U as A} from "./dep.ts"',
    ]) {
      assert.equal(requests(js(s + ';' + flag, verbatimModuleSyntax)).length, Number(verbatimModuleSyntax));
      if (verbatimModuleSyntax) assert.throws(() => parse(s, option), /retained module request/);
      else assert.equal(renderRust(parse(s, option)), renderRust(parse('', option)));
    }
  }
});

test('value, namespace, mixed and bare imports remain distinct unsupported requests', () => {
  for (const [s, reason] of [
    ['import "./dep.ts"', /side-effect import/], ['import {} from "./dep.ts"', /empty runtime import/],
    ['import Alias from "./dep.ts"', /runtime value import/], ['import * as ns from "./dep.ts"', /runtime value import/],
    ['import Default, {type T} from "./dep.ts"', /runtime value import/],
    ['import {type as binding} from "./dep.ts"', /runtime value import/],
    ['import {type T, normal} from "./dep.ts"', /runtime value import/],
    ['import Alias = require("./dep.cjs")', /value import assignment/],
    ['export {type T, normal} from "./dep.ts"', /runtime value re-export/],
    ['export * from "./dep.ts"', /runtime value re-export/], ['export {} from "./dep.ts"', /retained module request/],
  ]) assert.throws(() => parse(s), reason);
  assert.throws(() => parseModule('unbound.ts', 'import { type T } from "./dep.ts"; export function f():string{return T}'), /unbound/);
  assert.throws(() => parseModule('unresolved.ts', 'import { type T } from "./dep.ts"; export const V:T = "v"'), /explicit string or boolean/);
});

test('partial scalar declarations retain only initialized immutable primitive bindings and authentic aliases', () => {
  const source = [
    'import side, { type Unresolved } from "./dep.ts";', 'export { external as Missing } from "./dep.ts";',
    'export { value as early, mutable, dead, dependency };',
    'const unit: Unit = 0x10; type Unit = number;',
    'let mutable = 8; const dead = later; const later = 21; const dependency = side;',
    'const value = (unit * 4 + 1) satisfies number; export const also = value as number;',
    'export const foreign:Unresolved = "x", bad = 50 as Unresolved, fromCall = effect();',
    'export const first = 1, second = first + 2; export const badType: string = false;',
    'export const object = { shared:true } as const;',
    'export const typed: Negative = -3; type Negative = -3;',
    'type Recursive = Recursive; export const cycle:Recursive = 1;',
    'export default (value === 65 ? "yes" : "no") as string;',
  ].join('\n');
  const out = partial(source, { exclude:['also'] });
  assert.deepEqual(out.exports.map(e => [e.name,e.type,e.dependencies]), [
    ['early','number',['unit']], ['first','number',[]], ['second','number',['first']],
    ['typed','number',[]], ['default','string',['value']],
  ]);
  assert.match(out.code, /const C_early: f64 = f64::from_bits\(0x4050400000000000\)/);
  assert.equal(partial(source, {exclude:['early','also','first','second','typed','default']}), undefined);
  for (const unsafe of [
    'export const a=globalThis["a"];', 'export const a=1n;', 'export var a=4;',
    'const a=1; export { a as x }; export { missing as x } from "./b.ts";',
    'import { a } from "./b.ts"; export { a };', 'export const [a]=[1];',
    'export function a(){return 1};', 'export const X = MISSING || true;',
    'type A = number; type A = string; export const x: A = "a";', 'export const x = ',
  ]) assert.equal(partial(unsafe), undefined);
});

test('Windows primitive declaration outputs match emitted TypeScript by number bits and UTF-16 units', {
  skip:process.platform !== 'win32',
}, async () => {
  const dep = 'data:text/javascript,export%20default%201';
  const source = [
    'import effect from "' + dep + '"; export const outside = effect + 1;',
    'export const LONE = "\\ud800" as const, astral = "\\u{1f642}" as const;',
    'export const mixed = LONE + "\\u0000" + astral;',
    'const base = 3; export { base as initial };',
    'export const negativeZero = -0, infinity = base / 0, rounded = 9_007_199_254_740_993;',
    'export const signed = -1 >>> 1, precision = base ** -100, yes = !!signed, no = !base;',
    'export default mixed === LONE ? "" : mixed;',
  ].join('\n');
  const result = partial(source);
  const emitted = await import('data:text/javascript;base64,' + Buffer.from(js(source)).toString('base64'));
  assert.ok(!result.exports.some(e => e.name === 'outside'));
  const main = ['mod values;', 'fn main(){'];
  const expected = [];
  for (const { name, rust, type } of result.exports) {
    const symbol = 'values::' + rust;
    if (type === 'number') {
      main.push('println!("{:016x}", ' + symbol + '.to_bits());');
      const bits = Buffer.alloc(8);
      bits.writeDoubleBE(emitted[name]);
      expected.push(bits.toString('hex'));
    } else if (type === 'string') {
      main.push('println!("{:?}", ' + symbol + ');');
      expected.push('[' + units(emitted[name]).join(', ') + ']');
    } else {
      main.push('println!("{}", ' + symbol + ');');
      expected.push(String(emitted[name]));
    }
  }
  const dir = mkdtempSync(join(tmpdir(), 'language-declarations-'));
  try {
    writeFileSync(join(dir, 'values.rs'), result.code);
    writeFileSync(join(dir, 'main.rs'), main.concat('}').join('\n'));
    const exe = join(dir, 'values.exe');
    const build = spawnSync('rustc', ['--edition=2021','main.rs','-o',exe], { cwd:dir, encoding:'utf8' });
    assert.equal(build.status, 0, build.error?.message ?? build.stderr);
    const run = spawnSync(exe, [], { cwd:dir, encoding:'utf8' });
    assert.equal(run.status, 0, run.error?.message ?? run.stderr);
    assert.deepEqual(run.stdout.trimEnd().split(/\r?\n/), expected);
  } finally {
    rmSync(dir, {force:true, recursive:true});
  }
});
