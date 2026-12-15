import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, cpSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { Script } from 'node:vm';
import { spreadsheetResources as generatedResources } from '../app/spreadsheet-resources.mjs';
import { markdownPins } from './markdown-views.mjs';
import { prepareSpreadsheetPackages } from './prepare-spreadsheet.mjs';
import { spreadsheetPatchManifest, spreadsheetResources } from './spreadsheet-build.mjs';

const root = fileURLToPath(new URL('../', import.meta.url));
const patchDirectory = join(root, 'app/spreadsheet-patches');
const text = path => readFileSync(path, 'utf8');
const workerConfig = join(root, 'upstream/adapters/packages/client/ui-sidebar-documentpreview/tsdown.config.ts');
const patchBlob = path => {
  const bytes = readFileSync(path);
  return createHash('sha1').update('blob ' + bytes.length + '\0').update(bytes).digest('hex');
};

test('regenerate the classic worker compiler and its patch manifest from the upstream importer', () => {
  const upstream = text(join(root, 'upstream/browser-dependencies/pnpm-lock.yaml'));
  const npm = JSON.parse(text(join(root, 'package-lock.json'))).packages;
  const patch = name => readFileSync(join(patchDirectory, name.slice('patches/'.length)));
  assert.equal(spreadsheetPatchManifest(upstream, patch, npm), text(join(patchDirectory, 'manifest.json')));
  const pin = markdownPins(upstream, npm, 'packages/client/ui-sidebar-documentpreview');
  for (const name of ['@fortune-sheet/core', 'exceljs', 'fflate', 'papaparse', 'fast-xml-parser', 'xlsx']) pin(name);
  function alterIntegrity(name, version) {
    const changed = {...npm};
    for (const [key, record] of Object.entries(npm)) {
      if (key.endsWith('/' + name) && record.version === version) changed[key] = {...record, integrity:'changed'};
    }
    return changed;
  }
  for (const [name, dependency, version] of [
    ['xlsx', 'xlsx', '0.20.3'],
    ['exceljs', 'graceful-fs', '4.2.11'],
    ['fast-xml-parser', 'path-expression-matcher', '1.5.0'],
  ]) {
    const changed = alterIntegrity(dependency, version);
    assert.throws(() => markdownPins(upstream, changed, 'packages/client/ui-sidebar-documentpreview')(name),
      /Unmatched Markdown dependency/);
  }
  assert.throws(() => spreadsheetPatchManifest(upstream, () => Buffer.from('modified patch'), npm), /patch differs/);
  const badBinding = alterIntegrity('@rolldown/binding-win32-x64-msvc', '1.1.1');
  assert.throws(() => spreadsheetPatchManifest(upstream, patch, badBinding), /Unmatched spreadsheet compiler dependency/);
  const source = text(workerConfig);
  assert.equal(spreadsheetResources(source), text(join(root, 'app/spreadsheet-resources.mjs')));
  assert.throws(() => spreadsheetResources(source.replace("'src/client/excel/worker.ts'", "'unknown'")), /Unrecognized Excel worker binding/);
});

// These two patch index lines are stale in the pinned upstream bytes.
const fortunePostimages = {
  'dist/index.esm.js': '8261ae8dc17bd5ce9651cc4ac6cc40c6fee6e1af',
  'dist/index.js': '39528c32e92d2fb08c9818cce5c11f72a45511da',
};

function pristinePackages(target) {
  const patches = join(target, 'app/spreadsheet-patches');
  cpSync(patchDirectory, patches, {recursive:true});
  const files = [];
  for (const {name, file} of JSON.parse(text(join(patches, 'manifest.json')))) {
    const work = join(target, 'node_modules', name);
    const base = join(root, 'node_modules', name);
    mkdirSync(work, {recursive:true});
    copyFileSync(join(base, 'package.json'), join(work, 'package.json'));
    const reverse = [];
    const patchPath = join(patches, file);
    for (const [, path, before, indexedAfter] of text(patchPath)
      .matchAll(/^diff --git a\/(\S+) b\/\1\nindex (\w{40})\.\.(\w{40}) 100644$/gm)) {
      const installed = join(work, path);
      mkdirSync(dirname(installed), {recursive:true});
      copyFileSync(join(base, path), installed);
      const after = (name === '@fortune-sheet/core' && fortunePostimages[path]) || indexedAfter;
      const current = patchBlob(installed);
      if (current === after) reverse.push('--include=' + path);
      else assert.equal(current, before);
      files.push({installed, before, after});
    }
    if (reverse.length) {
      execFileSync('git', ['-c', 'core.autocrlf=false', 'apply', '--no-index', '--whitespace=nowarn',
        '--reverse', ...reverse, patchPath], {cwd:work});
    }
  }
  return files;
}

test('apply all nine package changes, reject corruption before replacing files, and resume a partial install', t => {
  const dir = mkdtempSync(join(tmpdir(), 'spreadsheet patch test '));
  t.after(() => rmSync(dir, {recursive:true, force:true}));
  const files = pristinePackages(dir);
  assert.equal(files.length, 9);
  for (const {installed, before} of files) assert.equal(patchBlob(installed), before);

  const last = files.find(file => file.installed.endsWith(join('lib', 'xlsx', 'xlsx.js'))).installed;
  const original = readFileSync(last);
  writeFileSync(last, 'unexpected bytes');
  assert.throws(() => prepareSpreadsheetPackages(dir), /Unexpected package bytes/);
  writeFileSync(last, original);
  for (const {installed, before} of files) assert.equal(patchBlob(installed), before);

  assert.equal(prepareSpreadsheetPackages(dir), 9);
  for (const {installed, after} of files) assert.equal(patchBlob(installed), after);
  assert.equal(prepareSpreadsheetPackages(dir), 0);
  writeFileSync(last, original);
  assert.equal(prepareSpreadsheetPackages(dir), 1);
  assert.equal(prepareSpreadsheetPackages(dir), 0);
});

test('the raw import emits a single classic worker with spreadsheet notices on Windows and POSIX', async () => {
  const [worker, notices] = generatedResources();
  const spec = './worker.js?raw';
  const id = worker.resolveId(spec, 'C:\\Preview\\app\\src\\documents\\excel\\parse.js?v=1');
  assert.equal(id, '\0dsh-excel-worker-source');
  assert.equal(worker.resolveId(spec, '/app/src/documents/excel/parse.js'), id);
  assert.equal(worker.resolveId(spec, '/app/src/other/parse.js'), null);
  assert.equal(worker.resolveId('./worker.js', '/app/src/documents/excel/parse.js'), null);
  assert.equal(worker.resolveId(spec), null);
  assert.equal(await worker.load('other'), null);

  let notice;
  notices.generateBundle.call({emitFile(asset) { notice = asset; }});
  assert.equal(notice.fileName, 'licenses/spreadsheet.txt');
  const xlsRoot = join(root, 'node_modules/xlsx');
  for (const path of [
    join(root, 'app/licenses/FortuneSheet.txt'),
    ...['exceljs', 'fast-xml-parser', 'papaparse', 'fflate'].map(name => join(root, 'node_modules', name, 'LICENSE')),
    ...readdirSync(xlsRoot).filter(name => /^(LICENSE|NOTICE)(\.|$)/u.test(name)).map(name => join(xlsRoot, name)),
  ]) {
    const expected = text(path).trimEnd().split('\n').map(line => '// ' + line).join('\n');
    assert.ok(notice.source.includes(expected), path);
  }

  const watched = [], dependencies = new Set();
  const module = await worker.load.call({
    resolve(source) { dependencies.add(source); return null; },
    addWatchFile(path) { watched.push(path.replaceAll('\\', '/')); },
  }, id);
  const prefix = 'export default ';
  assert.ok(module.startsWith(prefix) && module.endsWith(';'));
  const script = JSON.parse(module.slice(prefix.length, -1));
  assert.ok(script.includes(notice.source), 'the Blob carries the same notices as the emitted asset');
  new Script(script, {filename:'spreadsheet-worker.js'});
  for (const pkg of ['exceljs', '@fortune-sheet/core', 'papaparse', 'fast-xml-parser', 'fflate', 'xlsx', 'xlsx/dist/cpexcel.full.mjs']) {
    assert.ok(dependencies.has(pkg), pkg);
  }
  assert.ok(watched.some(path => path.endsWith('/src/documents/excel/worker.js')));
  assert.ok(watched.some(path => path.endsWith('/exceljs/dist/exceljs.js')));
});
