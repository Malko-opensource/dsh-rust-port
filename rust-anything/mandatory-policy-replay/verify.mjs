import {execFileSync} from 'node:child_process';
import {existsSync, writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {homedir} from 'node:os';
import {join, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

const fixture = fileURLToPath(new URL('.', import.meta.url));
const base = resolve(fixture, '../../..');
const implementation = resolve(process.argv[2] ?? join(base, 'dsh-rust-port'));
const reference = resolve(process.argv[3] ?? join(base, 'atlas-bot/reference/deepseek-harness'));
const require = createRequire(join(implementation, 'package.json'));
const ts = require('typescript');
const {revision} = require(join(implementation, 'inventory/all-files.json'));
const path = 'apps/desktop/src/mandatory-update-policy.ts';
const bytes = execFileSync('git', ['-C', reference, 'show', revision + ':' + path], {encoding:'utf8'});
const tree = ts.createSourceFile(path, bytes, ts.ScriptTarget.Latest, true);
const statements = new Map();
function visit(node) {
  if (ts.isVariableStatement(node)) {
    const entry = node.declarationList.declarations[0];
    if (entry && ts.isIdentifier(entry.name) && ['base', 'delay'].includes(entry.name.text)) {
      statements.set(entry.name.text, node.getText(tree));
    }
  }
  ts.forEachChild(node, visit);
}
visit(tree);
if (!statements.get('base')?.includes('this.failures') || !statements.get('delay')?.includes('this.random()')) {
  throw Error('Pinned schedule expressions missing');
}
const original = join(fixture, 'original');
writeFileSync(join(original, 'src/delay.ts'), `
export function nextDelay(interval: number, backoff: number, jitter: number, failures: number, sample: number): number {
  return ({config: {intervalMs: interval, maxBackoffMs: backoff, jitter}, failures, random: () => sample,
    compute() {
      ${statements.get('base')}
      ${statements.get('delay')}
      return delay
    }
  }).compute()
}
`);
writeFileSync(join(original, 'package.json'), '{"type":"module"}\n');
const contract = join(implementation, 'desktop/src/mandatory_policy_contract.rs');
const source = join(fixture, 'actual.rs');
const program = join(fixture, process.platform === 'win32' ? 'actual.exe' : 'actual');
writeFileSync(source, `
#[allow(dead_code)]
#[path = ${JSON.stringify(contract)}]
mod policy;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    println!("{}", policy::next_delay(args[0].parse().unwrap(), args[1].parse().unwrap(),
        args[2].parse().unwrap(), args[3].parse().unwrap(), args[4].parse().unwrap()));
}
`);
execFileSync(join(homedir(), '.cargo/bin', process.platform === 'win32' ? 'rustc.exe' : 'rustc'), [source, '-o', program], {stdio:'inherit'});
const adapter = join(fixture, 'actual.cjs');
writeFileSync(adapter, `const {execFileSync} = require('node:child_process');
module.exports.nextDelay = (...args) => Number(execFileSync(${JSON.stringify(program)}, args.map(String), {encoding:'utf8'}));
`);
const inputs = join(fixture, 'inputs.jsonl');
const cases = [[1000,1000],[1000,60000],[600000,3600000],[600000,2147483647],[2147483646,2147483647]]
  .flatMap(([interval, backoff]) => [0, 0.2, 1].flatMap(jitter =>
    [0,1,3,19,20,21,4294967295].flatMap(failures =>
      [0,0.25,0.5,0.999999999].map(sample =>
        JSON.stringify({fn:'nextDelay', args:[interval,backoff,jitter,failures,sample]})))));
writeFileSync(inputs, cases.join('\n') + '\n');
const cli = join(fixture, '../node_modules/rust-anything/bin/rust-anything.js');
const bridge = join(fixture, 'bridge');
const run = args => execFileSync(process.execPath, [cli, ...args], {cwd: fixture, stdio:'inherit'});
if (!existsSync(join(bridge, 'rust-anything.json'))) run(['bridge', original, 'src/delay.ts', '--kind', 'wasm', '-o', bridge]);
run(['record', bridge, '--count', '0', '--inputs', inputs]);
run(['diff', bridge, '--module', adapter]);
