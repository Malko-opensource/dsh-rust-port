import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const fixture = fileURLToPath(new URL('.', import.meta.url));
const runtime = resolve(process.argv[2] ?? join(fixture, '../../..', 'dsh-rust-port'));
const env = { ...process.env, DSH_IMAGE_PROJECTION: join(runtime, 'runtime/src/session_history/image_projection.rs') };
const cargo = join(homedir(), '.cargo', 'bin', process.platform === 'win32' ? 'cargo.exe' : 'cargo');
execFileSync(cargo, ['build', '--locked', '--offline', '--quiet'], { cwd: join(fixture, 'actual'), env, stdio: 'inherit' });

const blocks = [{ type: 'text', text: 'sample' }, { type: 'image' },
  { type: 'image', offloaded: true }, { type: 'image', offloaded: false }];
const cases = [[]];
let level = cases.slice();
for (let length = 0; length < 3; length++) {
  level = level.flatMap(content => blocks.map(block => [...content, block]));
  cases.push(...level);
}
const inputs = join(fixture, 'inputs.jsonl');
writeFileSync(inputs, cases.flatMap(content => [0, 1, 2, 3, 4].map(count =>
  JSON.stringify({ fn: 'selectImageIndexes', args: [JSON.stringify({ content }), count] })
)).join('\n') + '\n');

const cli = join(fixture, '../node_modules/rust-anything/bin/rust-anything.js');
const bridge = join(fixture, 'bridge');
for (const args of [
  ['record', bridge, '--count', '0', '--inputs', inputs],
  ['diff', bridge, '--module', join(fixture, 'actual.cjs')],
]) {
  execFileSync(process.execPath, [cli, ...args], { cwd: fixture, env, stdio: 'inherit' });
}
