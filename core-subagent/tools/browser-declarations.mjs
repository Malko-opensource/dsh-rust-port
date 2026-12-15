import ts from 'typescript';

// Carry the complete browser module when every emitted import has a reviewed
// destination. Type-only edges disappear in JS. An unchanged TS module also
// retains its original public declarations and type-only imports.
export function browserModule(tree, { target, imports = {}, svelteDefaults = {} }, lockedPackages = {}, upstreamLock = '') {
  function containsJsx(node) {
    return ts.isJsxElement(node) || ts.isJsxSelfClosingElement(node) || ts.isJsxFragment(node) ||
      ts.forEachChild(node, child => containsJsx(child) || undefined) === true;
  }
  if (tree.parseDiagnostics.length || tree.languageVariant === ts.LanguageVariant.JSX && containsJsx(tree)) {
    throw Error('Invalid browser module: ' + tree.fileName);
  }
  const js = ts.transpileModule(tree.text, {
    compilerOptions: {target:ts.ScriptTarget.ES2022, module:ts.ModuleKind.ESNext, verbatimModuleSyntax:true}
  }).outputText;
  const output = ts.createSourceFile('browser.mjs', js, ts.ScriptTarget.Latest, true, ts.ScriptKind.JS);
  const edits = [], found = new Set();
  function inspect(node) {
    if (ts.isCallExpression(node) && (node.expression.kind === ts.SyntaxKind.ImportKeyword ||
        ts.isIdentifier(node.expression) && node.expression.text === 'require')) throw Error('Dynamic browser dependency: ' + tree.fileName);
    if (ts.isImportDeclaration(node) || ts.isExportDeclaration(node) && node.moduleSpecifier) {
      const spec = node.moduleSpecifier.text;
      if (!Object.hasOwn(imports, spec)) throw Error('Unreviewed browser dependency: ' + spec);
      found.add(spec);
      const destination = imports[spec];
      if (!/^\.{1,2}\//.test(destination)) {
        const pkg = destination.split('/').slice(0, destination.startsWith('@') ? 2 : 1).join('/');
        const locked = lockedPackages['node_modules/' + pkg];
        const key = pkg+'@'+locked?.version;
        const direct = [key,"'"+key+"'"].some(name =>
          upstreamLock.includes('\n  '+name+':\n    resolution: {integrity: '+locked?.integrity+'}\n'));
        const tarball = locked?.resolved?.startsWith('https://') &&
          upstreamLock.includes('\n  '+pkg+'@'+locked.resolved+':\n    resolution: {integrity: '+locked.integrity+', tarball: '+locked.resolved+'}\n');
        if (destination !== spec || !locked?.version || !locked.integrity || !(direct || tarball)) {
          throw Error('Missing locked browser dependency: ' + spec);
        }
      }
      if (Object.hasOwn(svelteDefaults, spec)) {
        const clause = ts.isImportDeclaration(node) && node.importClause;
        const names = clause && !clause.name && clause.namedBindings;
        const binding = names && ts.isNamedImports(names) && names.elements.length === 1 && names.elements[0];
        if (!destination.endsWith('.svelte') || !binding || (binding.propertyName ?? binding.name).text !== svelteDefaults[spec]) {
          throw Error('Unmatched Svelte component import: ' + spec);
        }
        edits.push([clause.getStart(output), clause.end, binding.name.text]);
      }
      if (spec !== destination) edits.push([node.moduleSpecifier.getStart(output), node.moduleSpecifier.end, JSON.stringify(destination)]);
    }
    ts.forEachChild(node, inspect);
  }
  inspect(output);
  if ([...Object.keys(imports), ...Object.keys(svelteDefaults)].some(k => !found.has(k))) throw Error('Browser dependency no longer emitted: ' + tree.fileName);
  if (target.endsWith('.ts')) {
    if (edits.length) throw Error('Retained TypeScript requires unchanged import paths');
    return tree.text;
  }
  let result = js;
  for (const [from, to, text] of edits.reverse()) result = result.slice(0, from) + text + result.slice(to);
  return result;
}

// Project selected declarations out of a mixed React module. Check the emitted
// JavaScript on its own so a removed type or a missing value cannot become a
// hidden dependency on the original component.
export function browserDeclarations(tree, { declarations, exports, imports = {}, specifiers = {} }) {
  const selected = new Set(declarations);
  const found = new Set();
  const lines = [];
  const imported = new Set();
  for (const stmt of tree.statements) {
    if (ts.isImportDeclaration(stmt)) {
      const names = imports[stmt.moduleSpecifier.text];
      const bindings = stmt.importClause?.namedBindings;
      if (!names || !bindings || !ts.isNamedImports(bindings) || stmt.importClause.isTypeOnly) continue;
      for (const item of bindings.elements) {
        if (!item.isTypeOnly && !item.propertyName && names.includes(item.name.text)) imported.add(item.name.text);
      }
    } else {
      const name = ts.isFunctionDeclaration(stmt) || ts.isClassDeclaration(stmt) ? stmt.name?.text :
        ts.isVariableStatement(stmt) && stmt.declarationList.declarations.length === 1 &&
        (stmt.declarationList.flags & ts.NodeFlags.Const) ? stmt.declarationList.declarations[0].name.getText(tree) : undefined;
      if (!selected.has(name)) continue;
      if (found.has(name)) throw Error('Duplicate browser declaration: ' + name);
      found.add(name);
      lines.push(stmt.getText(tree).replace(/^export\s+/, ''));
    }
  }
  if (found.size !== selected.size || exports.some(name => !found.has(name))) throw Error('Missing browser declaration');
  const headers = [];
  for (const [path, names] of Object.entries(imports)) {
    const target = specifiers[path] ?? path;
    if (!/^\.{1,2}\//.test(target) || names.some(name => !imported.has(name))) throw Error('Missing browser import: ' + path);
    headers.push('import { ' + names.join(', ') + ' } from ' + JSON.stringify(target) + ';');
  }
  lines.push('export { ' + exports.join(', ') + ' };');
  const js = ts.transpileModule(lines.join('\n'), {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext, removeComments: true }
  }).outputText;
  const options = {
    noEmit: true, allowJs: true, checkJs: true, strict: false, types: [], skipLibCheck: true,
    target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext, lib: ['lib.es2022.d.ts', 'lib.dom.d.ts']
  };
  const file = '/browser-projection.mjs';
  const host = ts.createCompilerHost(options);
  const base = host.getSourceFile.bind(host);
  // Imported value implementations belong to independently preserved browser modules.
  const externals = [...imported].map(name => '/** @type {any} */ let ' + name + ';');
  const projected = ts.createSourceFile(file, [...externals, js].join('\n'), options.target, true, ts.ScriptKind.JS);
  host.getSourceFile = (name, ...rest) => name === file ? projected : base(name, ...rest);
  const program = ts.createProgram([file], options, host);
  const errors = ts.getPreEmitDiagnostics(program).filter(d => d.category === ts.DiagnosticCategory.Error);
  if (errors.length) throw Error(tree.fileName + ': ' + ts.flattenDiagnosticMessageText(errors[0].messageText, '\n'));
  return [...headers, js].join('\n');
}
