import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { root } from './convert.mjs';

// Validate each logical file in the image; existence of the shared image alone
// cannot attest that a language or plugin icon made it into the executable.
export function resourceEvidence(resources) {
  const bytes = readFileSync(join(root,resources.data));
  const index = JSON.parse(readFileSync(join(root,resources.index),'utf8'));
  const locales = new Set(Object.values(index.locales).flatMap(languages => Object.values(languages)));
  const icons = new Set(Object.values(index.icons));
  const files = new Map();
  let offset = 0;
  for (const {path,gitBlob,kind,size,offset:start} of resources.entries) {
    const span = index.files[path];
    if (!Array.isArray(span) || span[0] !== start || span[1] !== size || start !== offset ||
        !Number.isSafeInteger(size) || size < 0 || files.has(path) || start + size > bytes.length) {
      throw Error('invalid resource image range: ' + path);
    }
    const data = bytes.subarray(start,start+size);
    const hash = createHash('sha1').update('blob ' + size + '\0').update(data).digest('hex');
    if (gitBlob !== hash || (kind === 'locale' && !locales.has(path)) || (kind === 'icon' && !icons.has(path))) {
      throw Error('unresolved or changed embedded resource: ' + path);
    }
    files.set(path,{kind,gitBlob,data});
    offset += size;
  }
  if (offset !== bytes.length || Object.keys(index.files).length !== files.size) throw Error('unindexed package bytes');
  return files;
}
