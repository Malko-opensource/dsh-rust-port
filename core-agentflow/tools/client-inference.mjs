import ts from 'typescript';

// Infer declarations with the original DOM compiler settings when isolated emit
// requires annotations. Only source modules with a closed, checked import graph
// participate. A global augmentation would make inference depend on other roots.
export function inferClientDeclarations(sources, roots, resolveModule) {
  const prefix = '/port-inference/';
  const options = {
    declaration:true, emitDeclarationOnly:true, strict:true, exactOptionalPropertyTypes:true,
    noUncheckedIndexedAccess:true, types:[], allowImportingTsExtensions:true, removeComments:true,
    lib:['lib.es2024.d.ts','lib.dom.d.ts','lib.dom.iterable.d.ts','lib.esnext.disposable.d.ts'],
    target:ts.ScriptTarget.ES2024, module:ts.ModuleKind.ESNext, moduleResolution:ts.ModuleResolutionKind.Bundler,
  };
  const nodes = new Map(), dependents = new Map(), rejected = new Set(), pending = new Set(roots);
  for (const path of pending) {
    const input = sources.get(path);
    if (!input) { rejected.add(path); continue; }
    const tree = ts.createSourceFile(prefix + path,input.toString(),options.target,true);
    const links = Object.create(null);
    nodes.set(path,{tree,links});
    if (tree.parseDiagnostics.length || !ts.isExternalModule(tree) || tree.hasNoDefaultLib ||
      tree.referencedFiles.length || tree.typeReferenceDirectives.length || tree.libReferenceDirectives.length ||
      /@ts-(?:ignore|nocheck|expect-error)\b/.test(tree.text)) rejected.add(path);
    function visit(node) {
      if (ts.isModuleDeclaration(node) || ts.isImportEqualsDeclaration(node)) rejected.add(path);
      const spec = ts.isImportDeclaration(node) || ts.isExportDeclaration(node) ? node.moduleSpecifier
        : ts.isImportTypeNode(node) ? node.argument.literal
        : ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword ? node.arguments[0] : undefined;
      if (spec) {
        const target = ts.isStringLiteralLike(spec) && resolveModule(spec.text,path);
        if (!target) rejected.add(path);
        else if (!Object.hasOwn(links,spec.text)) {
          links[spec.text] = target;
          pending.add(target);
          if (!dependents.has(target)) dependents.set(target,new Set());
          dependents.get(target).add(path);
        }
      }
      ts.forEachChild(node,visit);
    }
    visit(tree);
  }
  function prune() {
    for (const path of rejected) {
      nodes.delete(path);
      for (const dependent of dependents.get(path) ?? []) rejected.add(dependent);
    }
  }
  prune();
  if (!nodes.size) return new Map();
  const host = ts.createCompilerHost(options), library = host.getSourceFile.bind(host);
  host.getSourceFile = (name,...args) => name.startsWith(prefix) ? nodes.get(name.slice(prefix.length))?.tree : library(name,...args);
  host.resolveModuleNames = (names, importer) => names.map(name => {
    const target = nodes.get(importer.slice(prefix.length))?.links[name];
    return target && {resolvedFileName:prefix+target,extension:ts.Extension.Ts};
  });
  const program = ts.createProgram([...nodes.values()].map(n=>n.tree.fileName),options,host);
  const errors = diagnostics => diagnostics.some(d => d.category === ts.DiagnosticCategory.Error);
  if (errors([...program.getOptionsDiagnostics(),...program.getGlobalDiagnostics()])) throw Error('Invalid client declaration compiler environment');
  for (const [path,{tree}] of nodes) if (errors(program.getSemanticDiagnostics(tree))) rejected.add(path);
  prune();
  const result = new Map();
  for (const [path,{tree,links}] of nodes) {
    let text;
    const emit = program.emit(tree,(name,content) => {
      if (name.endsWith('.d.ts')) text = content;
    },undefined,true);
    result.set(path,{text: emit.emitSkipped || errors(emit.diagnostics) ? undefined : text, links});
  }
  return result;
}
