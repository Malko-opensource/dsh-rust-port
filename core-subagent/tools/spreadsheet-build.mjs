import { createHash } from 'node:crypto';
import ts from 'typescript';
import { parse } from 'yaml';
import { namedFunction, popupTree, raw } from './popup-hooks.mjs';
import { lockedDependencyTree } from './markdown-views.mjs';

const packagePath = 'packages/client/ui-sidebar-documentpreview';
export const spreadsheetPatches = [
  {name:'@fortune-sheet/core', file:'@fortune-sheet__core@1.0.4.patch'},
  {name:'exceljs', file:'exceljs@4.4.0.patch'},
];

export function spreadsheetPatchManifest(lockText, readPatch, npmPackages) {
  const lock = parse(lockText);
  // tsdown exports the exact Rolldown it was built with. Our Vite config
  // imports that version through an npm alias, including its native bindings.
  const tsdown = lock.importers['.'].devDependencies.tsdown.version;
  const rolldown = lock.snapshots['tsdown@' + tsdown].dependencies.rolldown;
  const verify = lockedDependencyTree(lock, npmPackages, 'spreadsheet compiler', true);
  verify('rolldown', rolldown, 'node_modules/spreadsheet-rolldown');
  const patches = spreadsheetPatches.map(({name, file}) => {
    const pinned = lock.importers[packagePath].devDependencies[name].version;
    const [version] = pinned.split('(');
    const sha256 = createHash('sha256').update(readPatch('patches/' + file)).digest('hex');
    if (pinned !== version + '(patch_hash=' + sha256 + ')' ||
        lock.patchedDependencies[name + '@' + version] !== sha256) {
      throw Error('Spreadsheet parser patch differs from the pinned importer: ' + name);
    }
    return {name, version, file, sha256};
  });
  return JSON.stringify(patches, null, 2) + '\n';
}

// Project the upstream compiler and license reader together. The Vite plugin
// accepts only the parser's raw import and rejects outputs a Blob cannot load.
export function spreadsheetResources(source) {
  const tree = popupTree(packagePath + '/tsdown.config.ts', source);
  const declaration = tree.statements.flatMap(node => node.declarationList?.declarations ?? [])
    .find(node => node.name.text === 'excelWorker');
  if (!declaration || !ts.isArrayLiteralExpression(declaration.initializer) || declaration.initializer.elements.length !== 1) {
    throw Error('Unrecognized Excel worker plugin');
  }
  let worker = raw(declaration.initializer.elements[0]);
  const edits = [
    ["name: 'dsh-excel-worker-source',", "name: 'dsh-excel-worker-source', enforce: 'pre',"],
    ["resolveId(source) { return source === './worker.ts?raw'",
      "resolveId(source, importer) { return importer?.split('?')[0].replaceAll('\\\\', '/').endsWith('/src/documents/excel/parse.js') && source === './worker.js?raw'"],
    ["'src/client/excel/worker.ts'", "'src/documents/excel/worker.js'"],
    ['const parent = this;', "prepareSpreadsheetPackages(join(import.meta.dirname, '..'));\n            const parent = this;"],
    ["importer?.startsWith(join(import.meta.dirname, 'src'))",
      "importer?.replaceAll('\\\\', '/').startsWith(join(import.meta.dirname, 'src').replaceAll('\\\\', '/') + '/')"],
    // Rolldown's minifier keeps only the banner's first (legal) comment line, so the notices are
    // prepended to the minified chunk instead: the Blob then carries the same text as the asset.
    ["JSON.stringify(chunk.code)", "JSON.stringify(excelLicenseBanner() + '\\n' + chunk.code)"],
    ["if (chunk?.type !== 'chunk')", "if (result.output.length !== 1 || chunk?.type !== 'chunk' || chunk.imports.length || chunk.dynamicImports.length)"],
  ];
  for (const [before, after] of edits) {
    if (worker.split(before).length !== 2) throw Error('Unrecognized Excel worker binding ' + before);
    worker = worker.replace(before, () => after);
  }
  return [
    "import {readFileSync, readdirSync} from 'node:fs';",
    "import {createRequire} from 'node:module';",
    "import {dirname, join} from 'node:path';",
    "import * as Rolldown from 'spreadsheet-rolldown';",
    "import {prepareSpreadsheetPackages} from '../tools/prepare-spreadsheet.mjs';",
    "const require = createRequire(import.meta.url);",
    raw(namedFunction(tree, 'excelLicenseBanner')),
    'export function spreadsheetResources() {',
    '  return [' + worker + ', {',
    "    name: 'spreadsheet-notices',",
    "    generateBundle() { this.emitFile({type:'asset', fileName:'licenses/spreadsheet.txt', source:excelLicenseBanner()}); }",
    '  }];',
    '}',
    '',
  ].join('\n');
}
