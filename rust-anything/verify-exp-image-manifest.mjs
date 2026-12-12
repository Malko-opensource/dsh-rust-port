// Rebuild exp-webworker-runtime-image-manifest/src/port.rs from the product files, then record, build and diff.
import { spawnSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { delimiter, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks

const root = fileURLToPath(new URL('.', import.meta.url))
const runtime = FACTORY+'/dsh-rust-port/runtime/src'
const crate = join(root, 'exp-webworker-runtime-image-manifest')
const scalar = readFileSync(join(runtime, 'scalar_ops.rs'), 'utf8')
const numberText = scalar.slice(scalar.indexOf('/// Use the JSON formatter'), scalar.indexOf('pub fn utf8_byte_length('))
writeFileSync(join(crate, 'src', 'port.rs'), `//! Adapter for the product module, used only by this comparison.
#![forbid(unsafe_code)]

pub mod scalar_ops {
${numberText}}

#[rustfmt::skip]
#[path = "${runtime}/experimental/webworker_runtime/image_layout.rs"]
pub mod image_layout;
#[rustfmt::skip]
#[path = "${runtime}/experimental/webworker_runtime/image_manifest.rs"]
pub mod image_manifest;

/// Port of \`parseImageManifest\` (\`src/image-manifest.ts:68\`).
pub fn parse_image_manifest(value: serde_json::Value, path: String) -> Result<serde_json::Value, String> {
    image_manifest::parse_image_manifest(&value, &path).and_then(|m| serde_json::to_value(m).map_err(|e| e.to_string()))
}
`)
const cli = join(root, 'node_modules', 'rust-anything', 'bin', 'rust-anything.js')
const env = { ...process.env, PATH: process.env.PATH + delimiter + join(homedir(), '.cargo', 'bin') }
for (const args of [
  ['record', crate, '--messages', '--inputs', join(root, 'exp-webworker-runtime-image-manifest-inputs.jsonl')],
  ['build', crate],
  ['diff', crate],
]) {
  const result = spawnSync(process.execPath, [cli, ...args], { cwd: root, env, stdio: 'inherit' })
  if (result.error) throw result.error
  if (result.status !== 0) process.exit(result.status ?? 1)
}
