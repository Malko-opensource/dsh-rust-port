import ts from 'typescript';
import {posix} from 'node:path';

class UnsupportedDataExpression extends Error {}

function rustText(text) {
  // Rust source strings cannot contain an unpaired surrogate. Keys outside
  // this subset stay pending; value strings have a separate UTF-16 route.
  if (!text.isWellFormed()) throw new UnsupportedDataExpression('object key or binding requires UTF-16 units');
  return '"' + [...text].map(c => {
    if (c === '"') return '\\"';
    if (c === '\\') return '\\\\';
    const point = c.codePointAt(0);
    return point < 32 || point === 127 ? '\\u{' + point.toString(16) + '}' : c;
  }).join('') + '"';
}

const allowedModifier = m => m.kind === ts.SyntaxKind.ExportKeyword;
const math = new Map([
  [ts.SyntaxKind.PlusToken, (a,b) => a+b], [ts.SyntaxKind.MinusToken, (a,b) => a-b],
  [ts.SyntaxKind.AsteriskToken, (a,b) => a*b], [ts.SyntaxKind.SlashToken, (a,b) => a/b],
  [ts.SyntaxKind.PercentToken, (a,b) => a%b], [ts.SyntaxKind.AsteriskAsteriskToken, (a,b) => a**b]
]);
function dataExpression(tree,symbols,fail) {
  function number(value) {
    const bytes = Buffer.alloc(8);
    bytes.writeDoubleBE(value);
    return { code: 'D::Number(f64::from_bits(0x' + bytes.toString('hex') + '))', numeric: value };
  }
  function value(node) {
    if (ts.isParenthesizedExpression(node) || ts.isAsExpression(node) || ts.isSatisfiesExpression(node)
        || ts.isTypeAssertionExpression(node)) return value(node.expression);
    if (ts.isStringLiteralLike(node)) {
      if (node.text.isWellFormed()) return { code: 'D::Text(' + rustText(node.text) + ')' };
      const units = Array.from({length: node.text.length}, (_,i) => node.text.charCodeAt(i));
      return { code: 'D::Units(&[' + units.join(', ') + '])' };
    }
    if (ts.isNumericLiteral(node)) return number(Number(node.text));
    if (ts.isPrefixUnaryExpression(node) && [ts.SyntaxKind.PlusToken,ts.SyntaxKind.MinusToken].includes(node.operator)) {
      const item = value(node.operand);
      if (typeof item.numeric === 'number') return number(node.operator === ts.SyntaxKind.MinusToken ? -item.numeric : item.numeric);
    }
    if (ts.isBinaryExpression(node) && math.has(node.operatorToken.kind)) {
      const a = value(node.left), b = value(node.right);
      if (typeof a.numeric === 'number' && typeof b.numeric === 'number') return number(math.get(node.operatorToken.kind)(a.numeric, b.numeric));
    }
    if (node.kind === ts.SyntaxKind.TrueKeyword || node.kind === ts.SyntaxKind.FalseKeyword) return { code: 'D::Bool(' + node.getText(tree) + ')' };
    if (node.kind === ts.SyntaxKind.NullKeyword) return { code: 'D::Null' };
    if (ts.isIdentifier(node) && symbols.has(node.text)) return { ...symbols.get(node.text), code: 'D::Ref(' + rustText(node.text) + ')' };
    if (ts.isArrayLiteralExpression(node)) {
      return { code: 'D::Array(&[' + node.elements.map(n => value(n).code).join(',\n') + '])' };
    }
    if (ts.isObjectLiteralExpression(node)) {
      const entries = node.properties.map(p => {
        if (!ts.isPropertyAssignment(p) && !ts.isShorthandPropertyAssignment(p)) fail(p, 'computed object behavior');
        if (!ts.isIdentifier(p.name) && !ts.isStringLiteral(p.name)) fail(p, 'computed object key');
        if (p.name.text === '__proto__' || p.objectAssignmentInitializer) fail(p, 'object prototype or default');
        return '(' + rustText(p.name.text) + ', ' + value(p.initializer ?? p.name).code + ')';
      });
      return { code: 'D::Object(&[' + entries.join(',\n') + '])' };
    }
    fail(node, 'outside native data expressions');
  }
  return value;
}

export function nativeDataModule(path, source, resolveImport) {
  const tree = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true);
  const symbols = new Map(), expressions = [], publicNames = new Set(), imports = new Map();
  function fail(node, detail) {
    const position = tree.getLineAndCharacterOfPosition(node.getStart(tree));
    throw Error(path + ':' + (position.line + 1) + ':' + (position.character + 1) + ': ' + detail);
  }
  if (tree.parseDiagnostics.length || !ts.isExternalModule(tree)) fail(tree, 'a valid ESM is required');
  const value = dataExpression(tree,symbols,fail);
  function imported(node) {
    if (!resolveImport || !ts.isStringLiteral(node) || !/^\.{1,2}\//.test(node.text)) fail(node, 'unresolved data module');
    const dependency = resolveImport(node.text);
    if (!dependency) fail(node, 'unresolved data dependency');
    imports.set(node.text, dependency.path);
    return dependency;
  }
  function external(node, dependency, name) {
    if (!dependency.exports.includes(name)) fail(node, 'missing native data export');
    return 'D::External(' + rustText(dependency.path) + ', ' + rustText(name) + ')';
  }
  function declare(node, name, v, exported) {
    if (symbols.has(name)) fail(node, 'duplicate local binding');
    symbols.set(name, v);
    if (exported) publicNames.add(name);
    expressions.push({ name, exported, code: v.code });
  }
  // ESM imports are initialized before local const declarations regardless of
  // textual order. A dependency is admissible only after its full initializer
  // is known to be data-only and its import graph closed and acyclic.
  for (const item of tree.statements) {
    if (!ts.isImportDeclaration(item) || item.importClause?.isTypeOnly) continue;
    if (item.attributes) fail(item, 'import attributes');
    const dep = imported(item.moduleSpecifier);
    if (!item.importClause) continue;
    const {name, namedBindings} = item.importClause;
    if (name) declare(item, name.text, {code:external(item, dep, 'default')}, false);
    if (namedBindings && !ts.isNamedImports(namedBindings)) fail(item, 'namespace import');
    for (const e of namedBindings?.elements ?? []) {
      if (!e.isTypeOnly) declare(e, e.name.text, {code: external(e, dep, (e.propertyName ?? e.name).text)}, false);
    }
  }
  for (const item of tree.statements) {
    if (ts.isTypeAliasDeclaration(item) || ts.isInterfaceDeclaration(item) ||
        ts.isImportDeclaration(item) || ts.isExportDeclaration(item)) continue;
    if (ts.isExportAssignment(item)) {
      if (item.isExportEquals || item.modifiers?.length || publicNames.has('default')) fail(item, 'unsupported or duplicate default export');
      // An expression default is evaluated at this point. The anonymous default
      // binding is exported but is never available as a local identifier.
      const result = value(item.expression);
      publicNames.add('default');
      expressions.push({name:'default', exported:true, alias:true, code:result.code});
      continue;
    }
    if (!ts.isVariableStatement(item) || (item.declarationList.flags & ts.NodeFlags.BlockScoped) !== ts.NodeFlags.Const
        || item.modifiers?.some(m => !allowedModifier(m))) fail(item, 'requires executable module translation');
    const exported = Boolean(item.modifiers?.some(allowedModifier));
    for (const decl of item.declarationList.declarations) {
      if (!ts.isIdentifier(decl.name) || !decl.initializer || symbols.has(decl.name.text)) fail(decl, 'requires a unique initialized binding');
      const v = value(decl.initializer);
      declare(decl, decl.name.text, v, exported);
    }
  }
  // Use disjoint internal names for export aliases, including an alias that
  // coincides with a different non-exported local. Alias emission follows TDZ.
  for (const item of tree.statements) {
    if (!ts.isExportDeclaration(item) || item.isTypeOnly) continue;
    if (item.attributes || !item.exportClause || !ts.isNamedExports(item.exportClause)) fail(item, 'unsupported re-export form');
    const dep = item.moduleSpecifier && imported(item.moduleSpecifier);
    for (const e of item.exportClause.elements) {
      if (e.isTypeOnly) continue;
      const name = e.name.text, local = (e.propertyName ?? e.name).text;
      const code = dep ? external(e,dep,local) : symbols.has(local) ? 'D::Ref(' + rustText(local) + ')' : null;
      if (!code || publicNames.has(name)) fail(e, 'missing or duplicate export');
      publicNames.add(name);
      expressions.push({ name, exported:true, code, alias:true });
    }
  }
  if (!expressions.some(item => item.exported)) fail(tree, 'no exported binding');
  const code = 'use crate::data_values::Declaration as D;\n\npub static DECLARATIONS: &[(&str, bool, bool, D)] = &[\n' +
    expressions.map(item => '    (' + rustText(item.name) + ', ' + item.exported + ', ' + Boolean(item.alias) + ', ' + item.code + '),').join('\n') + '\n];\n';
  const defaultRead = tree.statements.some(ts.isExportAssignment) ?
    '\npub fn default_export(realm: &mut crate::data_values::Modules) -> crate::data_values::Value {\n' +
    '    realm.load(' + rustText(path) + ').expect("registered data module")["default"].clone()\n}\n' : '';
  return { code:code+defaultRead, exports: [...publicNames], imports: Object.fromEntries(imports) };
}

export function dataGraph(candidates) {
  const good = new Map(), bad = new Set(), visiting = new Set();
  function compile(path) {
    if (good.has(path)) return good.get(path);
    if (bad.has(path) || visiting.has(path) || !candidates.has(path)) return undefined;
    visiting.add(path);
    try {
      const data = nativeDataModule(path, candidates.get(path).toString('utf8'), name => {
        const base = posix.join(posix.dirname(path), name);
        const target = [base, base.replace(/\.js$/, '.ts'), base + '.ts', base + '/index.ts'].find(p => candidates.has(p));
        return target && compile(target);
      });
      const entry = { path, ...data };
      good.set(path, entry);
      return entry;
    } catch { bad.add(path); }
    finally { visiting.delete(path); }
  }
  for (const path of candidates.keys()) compile(path);
  return good;
}

// These functions run at the declaration's position in the original module.
// They construct fresh objects; the containing module owns the resulting binding.
export function dataInitializers(path,source) {
  const tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true);
  if (tree.parseDiagnostics.length || !ts.isExternalModule(tree)) return;
  const lower=dataExpression(tree,new Map(),(_,message)=>{throw new UnsupportedDataExpression(message);});
  const items=[];
  const names=new Set(), duplicates=new Set();
  for (const stmt of tree.statements) {
    if (!ts.isVariableStatement(stmt)) continue;
    for (const d of stmt.declarationList.declarations) if (ts.isIdentifier(d.name)) {
      if (names.has(d.name.text)) duplicates.add(d.name.text);
      names.add(d.name.text);
    }
  }
  const code=['#![allow(non_snake_case,dead_code)]','use crate::data_values::{Declaration as D,Value};'];
  for (const stmt of tree.statements) {
    if (!ts.isVariableStatement(stmt) || (stmt.declarationList.flags & ts.NodeFlags.BlockScoped)!==ts.NodeFlags.Const ||
        stmt.modifiers?.some(m=>!allowedModifier(m))) continue;
    for (const decl of stmt.declarationList.declarations) {
      if (!ts.isIdentifier(decl.name) || duplicates.has(decl.name.text) || !/^[A-Za-z_][A-Za-z0-9_]*$/.test(decl.name.text)) continue;
      let expr=decl.initializer;
      if (!expr) continue;
      while (ts.isAsExpression(expr) || ts.isSatisfiesExpression(expr) || ts.isTypeAssertionExpression(expr) || ts.isParenthesizedExpression(expr))
        expr=expr.expression;
      if (!ts.isArrayLiteralExpression(expr) && !ts.isObjectLiteralExpression(expr)) continue;
      let body;
      try { body=lower(expr).code; }
      catch (error) { if (error instanceof UnsupportedDataExpression) continue; throw error; }
      const name=decl.name.text, symbol='init_'+name;
      items.push({name,symbol,start:decl.initializer.getStart(tree),end:decl.initializer.end,
        exported:!!stmt.modifiers?.some(allowedModifier)});
      code.push('pub fn '+symbol+'() -> Value {\n    const LITERAL: D = '+body+';\n    crate::data_values::instantiate_literal(&LITERAL)\n}');
    }
  }
  if (items.length) return {items,code:code.join('\n\n')+'\n'};
}
