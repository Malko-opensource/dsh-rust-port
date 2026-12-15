import ts from 'typescript';
import { posix } from 'node:path';
import {fileURLToPath} from 'node:url';
import {browserModeRead,browserModeTypes} from './browser-libraries.mjs';
import { pinnedModule } from './remote-errors.mjs';

// The upstream source facade can point the client entry elsewhere than the
// published package's declaration path. Resolve the longest matching prefix
// once per bare specifier, using only blobs present in the pinned inventory.
export function clientResolver(sources, packages, paths = {}) {
  const stars = Object.keys(paths).filter(key => key.includes('*')).map(key => {
    const [head,tail] = key.split('*'); return {key,head,tail};
  }).sort((a,b) => b.head.length - a.head.length);
  const publicPaths = new Map();
  return (spec, parent) => {
    if (spec.startsWith('.')) return pinnedModule(sources,packages,spec,parent);
    if (publicPaths.has(spec)) return publicPaths.get(spec);
    const pattern = Object.hasOwn(paths,spec) ? {key:spec} :
      stars.find(({head,tail}) => spec.startsWith(head) && spec.endsWith(tail) && spec.length >= head.length + tail.length);
    let found;
    for (const entry of paths[pattern?.key] ?? []) {
      const inner = pattern.head === undefined ? '' : spec.slice(pattern.head.length,spec.length-pattern.tail.length);
      const dest = posix.normalize(entry.replace('*',() => inner));
      found = [dest, dest + '.ts', posix.join(dest,'index.ts')].find(p => sources.has(p));
      if (found) break;
    }
    if (!pattern) found = pinnedModule(sources,packages,spec,parent);
    publicPaths.set(spec,found);
    return found;
  };
}

export function moduleSpecifier(node) {
  if (ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) return node.moduleSpecifier;
  if (ts.isImportTypeNode(node)) return node.argument.literal;
  if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword) return node.arguments[0];
}

export function linkClientSource(path, source, links, {augmentations=false}={}) {
  if (!Object.keys(links).length) return source;
  const tree = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true);
  const edits = [];
  function walk(node) {
    const spec = augmentations && ts.isModuleDeclaration(node) ? node.name : moduleSpecifier(node);
    if (spec && ts.isStringLiteralLike(spec) && Object.hasOwn(links, spec.text)) {
      edits.push([spec.getStart(tree), spec.end, JSON.stringify(links[spec.text])]);
    }
    ts.forEachChild(node, walk);
  }
  walk(tree);
  for (const [start, end, replacement] of edits.reverse()) source = source.slice(0,start) + replacement + source.slice(end);
  return source;
}

// Old generator runs can leave files on disk. Links into these generated trees
// must be supplied by the current conversion, including links from test suites.
export function requireCurrentBrowserLinks(output, adapters, values) {
  function check(owner, target) {
    if (/^app\/src\/(?:ported|client-modules|client-types)\//.test(target) && !output.has(target)) {
      throw Error('Browser import missing from current conversion: '+owner+' -> '+target);
    }
  }
  function relative(owner, imports) {
    for (const spec of Object.values(imports ?? {})) {
      if (spec.startsWith('.')) check(owner,posix.join(posix.dirname(owner),spec));
    }
  }
  for (const row of adapters) {
    if (row.browserModule) relative(row.browserModule.target,row.browserModule.imports);
    for (const target of Object.values(row.testImports ?? {})) check(row.path,target);
  }
  for (const row of values) relative(row.target,row.links);
}

// Statically close each browser entry over the pinned TypeScript tree. Code and
// type imports are both required: copying a type assertion without its source
// declaration would leave an incomplete client library. A shared host helper
// reached from here is only a browser dependency, never a completed Rust port.
export function clientModules(candidates, packages = new Map(), roots = candidates.keys(), paths = {}, libraries) {
  const resolve = clientResolver(candidates,packages,paths);
  const prefix = '/port-client/';
  const entryPaths = [...roots];
  const accepted = new Map(), pending = new Set(entryPaths);
  const options = {
    noEmit: true, strict: true, skipLibCheck: true, types: [],
    module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler,
    target: ts.ScriptTarget.ES2022, lib: ['lib.esnext.d.ts','lib.dom.d.ts','lib.dom.iterable.d.ts'],
    allowImportingTsExtensions: true, verbatimModuleSyntax: true
  };
  for (const path of pending) {
    const text = candidates.get(path).toString('utf8');
    const tree = ts.createSourceFile(prefix + path, text, options.target, true);
    if (!ts.isExternalModule(tree) || tree.parseDiagnostics.length || tree.hasNoDefaultLib
        || tree.referencedFiles.length || tree.typeReferenceDirectives.length || tree.libReferenceDirectives.length
        || /@ts-(?:ignore|nocheck|expect-error)\b/.test(text)) continue;
    const dependencies = new Map(), external = new Map();
    let supported = true;
    function dependency(spec) {
      if (!spec || !ts.isStringLiteralLike(spec)) { supported = false; return; }
      const target = resolve(spec.text,path);
      if (target) dependencies.set(spec.text, target);
      else {
        const pin=libraries?.pin(spec.text,path);
        if(!pin || !libraries.declared(spec.text,options)) supported=false;
        else external.set(spec.text,pin);
      }
    }
    function inspect(n) {
      if (!supported) return;
      const spec = moduleSpecifier(n);
      if (spec || ts.isCallExpression(n) && n.expression.kind === ts.SyntaxKind.ImportKeyword || ts.isImportTypeNode(n)) dependency(spec);
      if (ts.isModuleDeclaration(n) || ts.isImportEqualsDeclaration(n) || ts.isMetaProperty(n)
        || ts.isIdentifier(n) && ['require','__dirname','__filename','process','Buffer','eval','Function','Worker','SharedWorker'].includes(n.text) && !browserModeRead(n)
        || n.modifiers?.some(m => m.kind === ts.SyntaxKind.DeclareKeyword)) supported = false;
      ts.forEachChild(n, inspect);
    }
    inspect(tree);
    if (!supported) continue;
    accepted.set(path, {tree, dependencies, external});
    for (const target of dependencies.values()) pending.add(target);
  }
  function pruneDependencies() {
    let changed;
    do {
      changed = false;
      for (const [path, item] of accepted) {
        if ([...item.dependencies.values()].some(p => !accepted.has(p))) { accepted.delete(path); changed = true; }
      }
    } while (changed);
  }
  pruneDependencies();
  const host = ts.createCompilerHost(options);
  const originalSource = host.getSourceFile.bind(host);
  host.getSourceFile = (name, ...args) => name.startsWith(prefix)
    ? accepted.get(name.slice(prefix.length))?.tree : originalSource(name, ...args);
  host.resolveModuleNames = (names, importer) => names.map(name => {
    if(!importer.startsWith(prefix)) return ts.resolveModuleName(name,importer,options,ts.sys).resolvedModule;
    const row=accepted.get(importer.slice(prefix.length));
    if(row?.external.has(name)) return libraries.declared(name,options);
    const target=row?.dependencies.get(name);
    return target && { resolvedFileName: prefix + target, extension: ts.Extension.Ts, isExternalLibraryImport: false };
  });
  const modeTypes=fileURLToPath(new URL('../'+browserModeTypes,import.meta.url));
  const program = ts.createProgram([modeTypes,...[...accepted.keys()].map(p => prefix + p)], options, host);
  for (const diagnostic of ts.getPreEmitDiagnostics(program)) {
    if (diagnostic.category !== ts.DiagnosticCategory.Error) continue;
    if (!diagnostic.file?.fileName.startsWith(prefix)) throw Error(ts.flattenDiagnosticMessageText(diagnostic.messageText, '\n'));
    accepted.delete(diagnostic.file.fileName.slice(prefix.length));
  }
  pruneDependencies();
  // A rejected root may have pulled in otherwise valid helpers. Publish only
  // the dependency closure of surviving roots.
  const live = new Set([...entryPaths].filter(p => accepted.has(p)));
  const result = [];
  for (const path of live) {
    const {dependencies} = accepted.get(path), links = Object.create(null);
    for (const [specifier,target] of dependencies) {
      live.add(target);
      if (specifier.startsWith('.') && posix.join(posix.dirname(path),specifier) === target) continue;
      const relative = posix.relative(posix.dirname(path),target);
      links[specifier] = relative.startsWith('.') ? relative : './' + relative;
    }
    const external=[...accepted.get(path).external.values()];
    result.push({path, dependencies:[...dependencies.values()], links,...(external.length && {external})});
  }
  return result;
}
