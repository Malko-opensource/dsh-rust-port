import { spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { delimiter, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('.', import.meta.url));
const implementation = resolve(process.argv[2] ?? join(root, '..', '..', 'dsh-rust-port'));
const runtime = join(implementation, 'runtime', 'src');
const raster = readFileSync(join(runtime, 'raster', 'mod.rs'), 'utf8');
const scalar = readFileSync(join(runtime, 'scalar_ops.rs'), 'utf8');
const crate = join(root, 'geometry-port');
const port = join(crate, 'src', 'port.rs');
const template = readFileSync(join(root, 'port-original.rs'), 'utf8');
const minMax = scalar.slice(scalar.indexOf('pub fn min('), scalar.indexOf('pub fn code_points('));
const jsHelpers = raster.slice(raster.indexOf('fn js_min('), raster.indexOf('#[derive', raster.indexOf('fn js_round(')));

writeFileSync(port, template
  .replace(/mod scalar_ops \{[\s\S]+?\n\}\n/, () => 'mod scalar_ops {\n' + minMax + '}\n')
  .replace(/fn js_min\([\s\S]+?(?=\n#\[rustfmt::skip\])/, () => jsHelpers.replaceAll('crate::scalar_ops::', 'scalar_ops::'))
  .replace(/#\[path = ".*?"\]/, () => '#[path = ' + JSON.stringify(join(runtime, 'raster', 'geometry.rs')) + ']'));

const cli = join(root, 'node_modules', 'rust-anything', 'bin', 'rust-anything.js');
const env = { ...process.env, PATH: process.env.PATH + delimiter + join(homedir(), '.cargo', 'bin') };
for (const args of [
  ['record', crate, '--count', '0', '--inputs', join(root, 'geometry-inputs.jsonl')],
  ['build', crate],
  ['diff', crate],
]) {
  const result = spawnSync(process.execPath, [cli, ...args], { cwd: root, env, stdio: 'inherit' });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
}
