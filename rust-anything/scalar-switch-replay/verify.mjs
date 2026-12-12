import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const fixture = fileURLToPath(new URL('.', import.meta.url));
const backup = resolve(fixture, '../../..');
const implementation = resolve(process.argv[2] ?? join(backup, 'dsh-rust-port'));
const reference = resolve(process.argv[3] ?? join(backup, 'atlas-bot/reference/deepseek-harness'));
const require = createRequire(join(implementation, 'package.json'));
const ts = require('typescript');
const cli = join(fixture, '../node_modules/rust-anything/bin/rust-anything.js');
const originalDir = join(fixture, 'original');
const bridge = join(fixture, 'full-bridge');

const samples = [
  {
    path: 'packages/fs/fs-local/src/win32.ts',
    name: 'errnoCode',
    exportName: 'fsErrnoCode',
    arg: 'number',
    inputs: Array.from({ length: 300 }, (_, index) => index - 1),
  },
  {
    path: 'packages/session/session-persistence-jsonl/src/win32.ts',
    name: 'errnoCode',
    exportName: 'jsonlErrnoCode',
    arg: 'number',
    inputs: Array.from({ length: 300 }, (_, index) => index - 1),
  },
  {
    path: 'packages/experimental/hook-protocol/src/merge.ts',
    name: 'decisionForRank',
    arg: 'number',
    inputs: [-1, 0, 1, 2, 3, 4, 2.5, { $num: 'NaN' }],
  },
  {
    path: 'packages/session/session-persistence-sqlite/src/win32.ts',
    name: 'errnoCode',
    exportName: 'sqliteErrnoCode',
    arg: 'number',
    inputs: [...Array.from({ length: 300 }, (_, index) => index - 1), 1234, 4294967295, 2.5, { $num: 'NaN' }],
  },
  {
    path: 'packages/subagent/subagent-claude-code/src/run.ts',
    name: 'sdkFailureCategory',
    arg: 'string',
    inputs: ['error_max_turns', 'error_max_budget_usd', 'error_max_structured_output_retries', 'error_during_execution', 'error_MAX_turns', '', 'error_max_turns\0', 'ＳＵＣＣＥＳＳ', '🙂', { $utf16: [0xd800] }],
  },
];
const firstPass = join(implementation, 'first-pass');
const { revision: pin, manifest } = JSON.parse(readFileSync(join(firstPass, 'index.json'), 'utf8'));
const generated = new Map(JSON.parse(readFileSync(join(firstPass, manifest), 'utf8')).files
  .map(row => [row.path, row.outputs.find(path => path.endsWith('/functions.rs'))]));

let original = '';
let rust = '';
for (const sample of samples) {
  const text = execFileSync('git', ['-C', reference, 'show', pin + ':' + sample.path], { encoding: 'utf8' });
  const tree = ts.createSourceFile(sample.path, text, ts.ScriptTarget.Latest, true);
  const fn = tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === sample.name);
  const statement = fn.body.statements.find(ts.isSwitchStatement);
  const labels = new Set(statement.caseBlock.clauses.filter(ts.isCaseClause)
    .map(clause => clause.expression).filter(ts.isIdentifier).map(label => label.text));
  const constants = tree.statements.filter(ts.isVariableStatement).flatMap(node =>
    node.declarationList.declarations.filter(declaration => labels.has(declaration.name.getText(tree))));
  if (constants.length !== labels.size) throw new Error('Missing pinned switch labels');
  // The type annotation is compile-time only. Use string for the bridge ABI.
  const signatureEnd = fn.type.end - fn.getStart(tree);
  const typeStart = fn.type.getStart(tree) - fn.getStart(tree);
  const code = fn.getText(tree);
  const extracted = constants.map(declaration => 'const ' + declaration.getText(tree) + ';').join('\n') +
    '\nexport ' + code.slice(0, typeStart) + 'string' + code.slice(signatureEnd);
  const namespace = sample.exportName ?? sample.name;
  // The three Win32 sources each declare their own identically named constants.
  const wrapped = extracted.replace('export function', 'function') + '\nreturn ' + sample.name + ';';
  original += 'const original_' + namespace + ' = (() => {\n' + wrapped + '\n})();\n' +
    'export function ' + namespace + '(value: ' + sample.arg + '): string { return original_' + namespace + '(value); }\n';
  const file = generated.get(sample.path);
  if (!file) throw new Error('Missing generated module for ' + sample.name);
  const module = join(firstPass, manifest.split('/')[0], file);
  rust += '#[path = ' + JSON.stringify(module) + '] mod ' + namespace + ';\n';
}
writeFileSync(join(originalDir, 'src/switches.ts'), original);
const inputs = join(fixture, 'inputs.jsonl');
writeFileSync(inputs, samples.flatMap(sample => sample.inputs.map(arg =>
  JSON.stringify({ fn: sample.exportName ?? sample.name, args: [arg] }))).join('\n') + '\n');
const arms = samples.map(({ name, exportName = name, arg }) => {
  const input = arg === 'string'
    ? '&arg.split_whitespace().map(|code| code.parse::<u16>().unwrap()).collect::<Vec<_>>()'
    : 'arg.parse::<f64>().unwrap()';
  return '        Some(' + JSON.stringify(exportName) + ') => ' + exportName + '::f_' + name + '(' + input + '),';
}).join('\n');
rust += `
fn main() {
    use std::io::Read;
    let mut arg = String::new();
    std::io::stdin().read_to_string(&mut arg).unwrap();
    let result = match std::env::args().nth(1).as_deref() {
${arms}
        _ => unreachable!(),
    };
    print!("{}", String::from_utf16(&result).unwrap());
}
`;
const rustFile = join(fixture, 'compare.rs');
const exe = join(fixture, process.platform === 'win32' ? 'compare.exe' : 'compare');
writeFileSync(rustFile, '#![allow(non_snake_case)]\n' + rust);
const rustc = join(homedir(), '.cargo/bin', process.platform === 'win32' ? 'rustc.exe' : 'rustc');
execFileSync(rustc, ['--edition=2024', rustFile, '-o', exe], { stdio: 'inherit' });

for (const args of [
  ...(existsSync(join(bridge, 'rust-anything.json')) ? [] : [
    ['bridge', originalDir, 'src/switches.ts', '--out', bridge, '--end-state', 'scaffold'],
  ]),
  ['record', bridge, '--count', '0', '--inputs', inputs],
  ['diff', bridge, '--module', join(fixture, 'actual.cjs')],
]) {
  execFileSync(process.execPath, [cli, ...args], { cwd: fixture, stdio: 'inherit' });
}
