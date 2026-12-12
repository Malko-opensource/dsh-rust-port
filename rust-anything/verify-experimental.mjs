// Build an experimental port crate's src/port.rs from its template (product files included by path),
// then record (optional), build and diff it.
// Usage: node verify-experimental.mjs <crate> <template> [--no-record | record-args...]
// e.g. node verify-experimental.mjs exp-timeline-periods timeline-periods.rs --no-record
import { spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { delimiter, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('.', import.meta.url));
const [crateName, templateName, ...recordArgs] = process.argv.slice(2);
const runtime = resolve(root, '..', '..', 'dsh-rust-port', 'runtime', 'src');
const scalar = readFileSync(join(runtime, 'scalar_ops.rs'), 'utf8');
const start = scalar.lastIndexOf('///', scalar.indexOf('pub fn number_text('));
const numberText = scalar.slice(scalar.indexOf('pub fn number_text('), scalar.indexOf('pub fn utf8_byte_length('));
const minMax = scalar.slice(scalar.indexOf('pub fn min('), scalar.indexOf('pub fn code_points(')).replaceAll('pub fn ', 'fn ');
const jsText = readFileSync(join(runtime, 'js_text.rs'), 'utf8');
const spaceFns = jsText.slice(jsText.indexOf('pub(crate) fn space('), jsText.indexOf('pub fn trim('));
void start;
const crate = join(root, crateName);
writeFileSync(join(crate, 'src', 'port.rs'), readFileSync(join(root, 'exp-templates', templateName), 'utf8')
  .replaceAll('@RUNTIME@', runtime)
  .replace('@NUMBER_TEXT@', () => numberText.replace('pub fn number_text(', 'fn number_text('))
  .replace('@SPACE_FNS@', () => spaceFns)
  .replace('@MINMAX@', () => minMax));
const cli = join(root, 'node_modules', 'rust-anything', 'bin', 'rust-anything.js');
const env = { ...process.env, PATH: process.env.PATH + delimiter + join(homedir(), '.cargo', 'bin') };
const steps = [['build', crate], ['diff', crate]];
if (recordArgs.length > 0 && recordArgs[0] !== '--no-record') steps.unshift(['record', crate, ...recordArgs]);
for (const args of steps) {
  const result = spawnSync(process.execPath, [cli, ...args], { cwd: root, env, stdio: 'inherit' });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
}
