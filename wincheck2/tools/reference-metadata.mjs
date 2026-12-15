import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, posix } from 'node:path';
import { pathToFileURL } from 'node:url';
import ts from 'typescript';
import { referenceBytes } from './reference-values.mjs';

// Execute the pinned metadata function with Node's filesystem and package
// exports resolver. The staging directory holds only regular, owned assets.
export async function metadataReference(files, adapter) {
  const directory = mkdtempSync(join(tmpdir(),'metadata-'));
  const specs = new Set(['../absent','@absent/example']);
  try {
    for (const [path,file] of files) {
      if (file.kind !== 'manifest') continue;
      const pkg = JSON.parse(file.data);
      const sourcePrefix = posix.dirname(path) + '/';
      const dest = join(directory,'node_modules',pkg.name);
      specs.add(pkg.name);
      for (const key of Object.keys(pkg.exports ?? {})) {
        if (key.endsWith('/locale/*.json') || key.endsWith('/icon')) {
          specs.add(pkg.name + key.slice(1).replace(/\/(?:locale\/\*\.json|icon)$/,''));
        }
      }
      for (const [other,entry] of files) {
        if (!other.startsWith(sourcePrefix)) continue;
        const output = join(dest,other.slice(sourcePrefix.length));
        mkdirSync(dirname(output),{recursive:true});
        writeFileSync(output,entry.data);
      }
    }
    const source = referenceBytes(adapter).toString();
    const tree = ts.createSourceFile(adapter.path,source,ts.ScriptTarget.Latest,true);
    const shim = [
      "import {createRequire,isBuiltin} from 'node:module';",
      "const ModuleLoader = {fromInternal: () => ({version:'v2', resolveSync: (parent,{specifier}) => ({url:pathToFileURL(createRequire(parent).resolve(specifier)).href})})};",
      "import {pathToFileURL} from 'node:url';",
      "const realModuleFile = realpathSync;",
      "function barePackageName(s){ if (!s || /^[.#/\\\\]/.test(s) || s.includes(':') || isBuiltin(s)) return; const p=s.split('/'); return s.startsWith('@') ? (p.length>1?p.slice(0,2).join('/'):undefined):p[0]; }",
    ].join('\n');
    let body = source;
    for (const node of [...tree.statements].reverse()) {
      if (ts.isImportDeclaration(node) && !node.moduleSpecifier.text.startsWith('node:')) {
        body = body.slice(0,node.getStart(tree)) + body.slice(node.end);
      }
    }
    const js = ts.transpileModule(shim + '\n' + body,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText;
    const module = join(directory,'read.mjs');
    writeFileSync(module,js);
    const parent = pathToFileURL(module).href;
    const {readPluginMeta} = await import(parent);
    return Object.fromEntries([...specs].map(key => [key,readPluginMeta(key,parent) ?? null]));
  } finally {
    rmSync(directory,{recursive:true,force:true});
  }
}
