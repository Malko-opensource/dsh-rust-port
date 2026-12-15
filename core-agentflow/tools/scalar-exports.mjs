import {posix} from 'node:path';
import ts from 'typescript';

// Reuse the actual Rust constant at the end of a chain. A resolved binding
// describes its value after module initialization, not a substitute for it.
export function scalarExports(sources, known, tracked = sources) {
  const edges = new Map();
  function dependency(path, spec) {
    if (!spec || !/^\.{1,2}\//.test(spec)) return;
    const base = posix.join(posix.dirname(path),spec);
    const pathOptions = [base,base.replace(/\.js$/,'.ts'),base+'.ts',base+'/index.ts'];
    const target = pathOptions.find(p=>tracked.has(p));
    if (target && sources.has(target)) return target;
  }
  for (const [path,raw] of sources) {
    const tree = ts.createSourceFile(path,raw.toString('utf8'),ts.ScriptTarget.Latest,true);
    if (tree.parseDiagnostics.length) continue;
    const imported = new Map(), bindings = new Map(), locals = new Set();
    function local(name, target) {
      if (ts.isIdentifier(name)) {
        if (locals.has(name.text)) imported.delete(name.text);
        else if (target) imported.set(name.text,target);
        locals.add(name.text);
      } else if (ts.isBindingPattern(name)) {
        for (const element of name.elements) if (ts.isBindingElement(element)) local(element.name);
      }
    }
    for (const stmt of tree.statements) {
      if (ts.isImportDeclaration(stmt) && stmt.importClause) {
        const clause = stmt.importClause, list = clause.namedBindings;
        const target = !clause.isTypeOnly && !stmt.attributes && dependency(path,stmt.moduleSpecifier.text);
        if (clause.name) local(clause.name,target && [target,'default']);
        if (list && ts.isNamespaceImport(list)) local(list.name);
        if (list && ts.isNamedImports(list)) for (const e of list.elements)
          local(e.name,!e.isTypeOnly && target && [target,(e.propertyName ?? e.name).text]);
      } else if (ts.isVariableStatement(stmt)) {
        for (const d of stmt.declarationList.declarations) local(d.name);
      } else if (stmt.name && !ts.isInterfaceDeclaration(stmt) && !ts.isTypeAliasDeclaration(stmt)) local(stmt.name);
    }
    function publish(name, edge) {
      bindings.set(name,bindings.has(name) ? undefined : edge);
    }
    for (const stmt of tree.statements) {
      if (ts.isExportDeclaration(stmt) && stmt.exportClause && ts.isNamedExports(stmt.exportClause)) {
        const target = dependency(path,stmt.moduleSpecifier?.text);
        for (const spec of stmt.exportClause.elements) {
          const original = (spec.propertyName ?? spec.name).text;
          const edge = stmt.moduleSpecifier ? target && [target,original] : imported.get(original);
          publish(spec.name.text,!stmt.isTypeOnly && !spec.isTypeOnly && !stmt.attributes && edge);
        }
      } else if (stmt.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)) {
        if (ts.isVariableStatement(stmt)) {
          const immutable = (stmt.declarationList.flags & ts.NodeFlags.BlockScoped) === ts.NodeFlags.Const;
          for (const d of stmt.declarationList.declarations) {
            if (ts.isIdentifier(d.name)) publish(d.name.text,immutable && !d.type && d.initializer && ts.isIdentifier(d.initializer)
              && imported.get(d.initializer.text));
          }
        } else if (stmt.name && ts.isIdentifier(stmt.name)) {
          publish(stmt.modifiers.some(m=>m.kind===ts.SyntaxKind.DefaultKeyword)?'default':stmt.name.text);
        }
      }
    }
    edges.set(path,bindings);
  }
  function origin(path,name) {
    const visited = new Set();
    while (!known.get(path)?.has(name)) {
      const key = path+'\0'+name, edge = edges.get(path)?.get(name);
      if (!edge || visited.has(key)) return;
      visited.add(key);
      [path,name] = edge;
    }
    return {owner:path,original:name,...known.get(path).get(name)};
  }
  const result = new Map();
  for (const [path,names] of edges) {
    const exports = [];
    for (const [name,edge] of names) {
      if (!edge || known.get(path)?.has(name) || !/^[A-Za-z_][A-Za-z0-9_]*$/.test(name)) continue;
      const binding = origin(...edge);
      if (binding) exports.push({name,...binding});
    }
    if (exports.length) result.set(path,exports);
  }
  return result;
}
