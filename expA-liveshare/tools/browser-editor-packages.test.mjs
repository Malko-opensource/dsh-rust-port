import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import ts from 'typescript';
import {root} from './convert.mjs';
import {browserLibraries} from './browser-libraries.mjs';
import {editorPackages,editorPatchManifest} from './browser-editor-packages.mjs';
import {applyPackagePatches} from './prepare-spreadsheet.mjs';

test('the input editor links the upstream patched library and its exact scoped dependencies',()=>{
  const lock=readFileSync(join(root,'upstream/browser-dependencies/pnpm-lock.yaml'),'utf8');
  const npm=JSON.parse(readFileSync(join(root,'package-lock.json'))).packages;
  const read=file=>readFileSync(join(root,'app/editor-patches',file));
  const manifest=editorPatchManifest(lock,npm,read);
  assert.deepEqual(manifest,JSON.parse(read('manifest.json')));
  assert.equal(applyPackagePatches(root,manifest,read,{checkOnly:true}),0);
  const libraries=browserLibraries(lock,npm), path='packages/client/ui-conversation/src/client/input/editor/runtime.ts';
  for (const spec of editorPackages) {
    assert.equal(libraries.pin(spec,path)?.version,'0.49.0');
    assert.equal(libraries.declared(spec,{module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler})?.packageId.name,spec);
  }
  assert.equal(libraries.pin('lexical','packages/util/brand/src/index.ts'),undefined);
  assert.throws(()=>editorPatchManifest(lock,npm,()=>Buffer.from('other')),/patch differs/);
  const dep=Object.entries(npm).find(([key])=>key.endsWith('node_modules/@preact/signals-core'));
  assert.throws(()=>editorPatchManifest(lock,{...npm,[dep[0]]:{...dep[1],integrity:'different'}},read),/Unmatched/);
});
