import {editorPackages} from './browser-editor-packages.mjs';
import { parse } from 'yaml';
import ts from 'typescript';
import { posix, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../',import.meta.url));
const packageName=spec=>spec.startsWith('@')?spec.split('/').slice(0,2).join('/'):spec.split('/')[0];
const supported = new Set(['zustand/vanilla','zustand/middleware','immer','clsx','fuzzysort','big.js','zod','picomatch/posix']);
export const browserModeTypes = 'tools/ui-test/browser-mode.d.ts';

// Each upstream workspace can pin a different version of the same package.
export function browserLibraries(lockText, npmPackages) {
  const {importers,packages} = parse(lockText);
  const typings = new Map();
  function pin(spec, path) {
    if (!supported.has(spec) && !editorPackages.has(spec)) return;
    let dir = posix.dirname(path);
    while (!Object.hasOwn(importers,dir)) {
      const parent = posix.dirname(dir);
      if (parent === dir) return;
      dir = parent;
    }
    const name = packageName(spec), importer = importers[dir];
    const dep = importer.dependencies?.[name] ?? importer.optionalDependencies?.[name] ?? importer.devDependencies?.[name];
    const version = dep?.version?.split('(')[0];
    const actual = npmPackages['node_modules/'+name];
    if (!version || actual?.version !== version || !actual.integrity ||
        packages[name+'@'+version]?.resolution?.integrity !== actual.integrity) return;
    return {specifier:spec,importer:dir,version,integrity:actual.integrity};
  }
  function declared(spec, options) {
    if (!supported.has(spec) && !editorPackages.has(spec)) return;
    // All callers use ESM with bundler resolution. Check the package actually
    // resolved from the app, including installs shadowed by app/node_modules.
    if (!typings.has(spec)) {
      const name = packageName(spec), expected = npmPackages['node_modules/'+name];
      const mod = ts.resolveModuleName(spec,resolve(root,'app/src/app.ts'),options,ts.sys).resolvedModule;
      const exact = expected && mod?.packageId?.name === name && mod.packageId.version === expected.version &&
        /\.d\.[cm]?ts$/.test(mod.resolvedFileName);
      typings.set(spec,exact ? mod : undefined);
    }
    return typings.get(spec);
  }
  return {pin,declared};
}

export function browserModeRead(node) {
  if (!ts.isIdentifier(node) || node.text !== 'process') return false;
  const env = node.parent, mode = env?.parent;
  if (!env || !ts.isPropertyAccessExpression(env) || env.expression !== node || env.questionDotToken || env.name.text !== 'env' ||
      !mode || !ts.isPropertyAccessExpression(mode) || mode.expression !== env || mode.questionDotToken || mode.name.text !== 'NODE_ENV') return false;
  let use = mode;
  while (ts.isParenthesizedExpression(use.parent) || ts.isNonNullExpression(use.parent) ||
      ts.isAsExpression(use.parent) || ts.isTypeAssertionExpression(use.parent) || ts.isSatisfiesExpression(use.parent)) use = use.parent;
  return !ts.isAssignmentTarget(mode) && !ts.isAssignmentTarget(use) && !ts.isDeleteExpression(use.parent);
}
