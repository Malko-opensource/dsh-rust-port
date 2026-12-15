// Apply the upstream patches to the exact npm tarballs. Stage all postimages
// before replacing individual files so interrupted installs can safely resume.
import { execFileSync } from 'node:child_process';
import { createHash, randomUUID } from 'node:crypto';
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const projectRoot = fileURLToPath(new URL('../', import.meta.url));

// The pinned FortuneSheet patch contains additional hunks after its index
// lines were generated. Git apply and patch -p1 on the original tarball
// independently produce these exact blobs. Scope them to the full patch hash.
const correctedPostimages = {
  '8791a230763dbf853fd65d627c68c31de37209992851377855e16cf08ea70532': {
    'dist/index.esm.js': '8261ae8dc17bd5ce9651cc4ac6cc40c6fee6e1af',
    'dist/index.js': '39528c32e92d2fb08c9818cce5c11f72a45511da',
  },
};

function gitBlob(path) {
  const bytes = readFileSync(path);
  return createHash('sha1').update('blob ' + bytes.length + '\0').update(bytes).digest('hex');
}

function stagePatch(root, staging, {name, version, file, sha256}, patch,checkOnly) {
  const base = join(root, 'node_modules', name);
  if (JSON.parse(readFileSync(join(base, 'package.json'))).version !== version) {
    throw Error('Unexpected ' + name + ' version');
  }
  const patchPath=join(staging,sha256+'.patch');
  if (createHash('sha256').update(patch).digest('hex') !== sha256) {
    throw Error('Package patch differs: ' + file);
  }

  const changes = [];
  const work = join(staging, name);
  const include = [];
  for (const part of patch.toString().split(/^diff --git /m).slice(1)) {
    const match = /^a\/(\S+) b\/\1\nindex ([a-f0-9]{40})\.\.([a-f0-9]{40}) 100644\n/.exec(part);
    if (!match || !match[1].split('/').every(segment =>
      /^[a-zA-Z0-9_.-]+$/.test(segment) && segment !== '.' && segment !== '..')) {
      throw Error('Unknown package patch path in ' + file);
    }
    const [, path, before, indexedAfter] = match;
    const after = correctedPostimages[sha256]?.[path] ?? indexedAfter;
    const installed = join(base, path);
    const current = gitBlob(installed);
    if (current === after) continue;
    if (checkOnly) throw Error('Patched package differs: '+name+'/'+path);
    if (current !== before) throw Error('Unexpected package bytes: ' + name + '/' + path);
    const src = join(work, path);
    mkdirSync(dirname(src), {recursive:true});
    copyFileSync(installed, src);
    // Git pathspecs always use the forward slashes from the original patch.
    include.push('--include=' + path);
    changes.push({src, installed, after});
  }
  if (changes.length) {
    writeFileSync(patchPath,patch);
    execFileSync('git', ['-c', 'core.autocrlf=false', 'apply', '--no-index', '--whitespace=nowarn',
      ...include, patchPath], {cwd:work});
  }
  return changes;
}

export function applyPackagePatches(root,manifest,readPatch,{checkOnly=false}={}) {
  const staging = mkdtempSync(join(tmpdir(), 'package-patches-'));
  try {
    const changes = manifest.flatMap(patch => stagePatch(root, staging, patch,readPatch(patch.file),checkOnly));
    for (const {src, after} of changes) {
      if (gitBlob(src) !== after) throw Error('Wrong patched file ' + src);
    }
    for (const {src, installed} of changes) {
      const tmp = installed + '.' + randomUUID() + '.tmp';
      try {
        copyFileSync(src, tmp);
        renameSync(tmp, installed);
      } finally {
        rmSync(tmp, {force:true});
      }
    }
    return changes.length;
  } finally {
    rmSync(staging, {recursive:true, force:true});
  }
}

function prepareInstalled(root,directory) {
  const dir=join(root,'app',directory);
  return applyPackagePatches(root,JSON.parse(readFileSync(join(dir,'manifest.json'))),file=>readFileSync(join(dir,file)));
}

export function prepareSpreadsheetPackages(root=projectRoot) { return prepareInstalled(root,'spreadsheet-patches'); }
export function prepareEditorPackages(root=projectRoot) { return prepareInstalled(root,'editor-patches'); }

// A Vite config can import this file after bundling it into a different module.
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  prepareSpreadsheetPackages();
  prepareEditorPackages();
}
