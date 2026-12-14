import { createHash, randomUUID } from 'node:crypto';
import { readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, extname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseModule, renderRust } from './language.mjs';

export const root = dirname(dirname(fileURLToPath(import.meta.url)));
export function baseline() {
  const data = JSON.parse(readFileSync(resolve(root, 'upstream/baseline.json'), 'utf8'));
  const generated = JSON.parse(readFileSync(resolve(root, 'upstream/translated.json'), 'utf8'));
  if (generated.revision !== data.revision) throw new Error('inconsistent source revision');
  return [...data.files, ...generated.rust].map(entry => {
    const source = resolve(root, entry.source);
    const bytes = readFileSync(source);
    const hash = createHash('sha1').update('blob ' + bytes.length + '\0').update(bytes).digest('hex');
    if (hash !== entry.gitBlob) throw new Error('source differs from pinned Git blob: ' + entry.path);
    return { ...entry, revision: data.revision, source, target: resolve(root, entry.target) };
  });
}

export function convert(source, target) {
  if (extname(source) !== '.ts' || extname(target) !== '.rs') throw new Error('expected input.ts and output.rs');
  const result = renderRust(parseModule(source, readFileSync(source, 'utf8')));
  const temp = target + '.' + randomUUID() + '.tmp';
  try {
    writeFileSync(temp, result, { flag: 'wx' });
    renameSync(temp, target);
  } finally {
    rmSync(temp, { force: true });
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const args = process.argv.slice(2);
    if (args.length !== 0 && args.length !== 2) throw new Error('usage: npm run convert -- [input.ts output.rs]');
    const entries = args.length ? [{ source: args[0], target: args[1] }] : baseline();
    for (const { source, target } of entries) {
      convert(source, target);
      console.log(target);
    }
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
