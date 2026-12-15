import ts from 'typescript';

// Select only the labels used by a mounted feature. Resolve local dictionary
// spreads in source order; computed/unknown keys might overwrite any label.
export function localeSubset(tree, keys) {
  const dictionaries = new Map();
  const selected = new Set(keys);
  for (const stmt of tree.statements) {
    if (!ts.isVariableStatement(stmt) || !stmt.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword)) continue;
    for (const decl of stmt.declarationList.declarations) {
      let value = decl.initializer;
      while (value && (ts.isAsExpression(value) || ts.isSatisfiesExpression(value) || ts.isParenthesizedExpression(value))) value = value.expression;
      if (!value || !ts.isObjectLiteralExpression(value)) continue;
      const rows = new Map();
      for (const p of value.properties) {
        if (ts.isSpreadAssignment(p) && ts.isIdentifier(p.expression) && dictionaries.has(p.expression.text)) {
          for (const [key, text] of dictionaries.get(p.expression.text)) rows.set(key, text);
        } else if (ts.isPropertyAssignment(p) && (ts.isStringLiteral(p.name) || ts.isIdentifier(p.name))) {
          if (!selected.has(p.name.text)) continue;
          if (!ts.isStringLiteralLike(p.initializer)) throw Error('Dynamic label: ' + p.name.text);
          rows.set(p.name.text, p.initializer.text);
        } else throw Error('Unresolved property in ' + decl.name.getText(tree));
      }
      if (rows.size !== selected.size) throw Error('Missing label in ' + decl.name.getText(tree));
      dictionaries.set(decl.name.getText(tree), rows);
    }
  }
  if (!dictionaries.has('en')) throw Error('Missing fallback dictionary');
  return [...dictionaries].map(([lang, rows]) => 'export const ' + lang + ' = ' + JSON.stringify(Object.fromEntries(rows), null, 2) + ';').join('\n') + '\n';
}

export function embeddedLocaleDictionaries(tree, declarationName) {
  const matches = [];
  function visit(node) {
    if (ts.isVariableDeclaration(node) && ts.isIdentifier(node.name) && node.name.text === declarationName) {
      matches.push(node.initializer);
    }
    ts.forEachChild(node, visit);
  }
  visit(tree);
  const [list] = matches;
  if (matches.length !== 1 || !list || !ts.isArrayLiteralExpression(list)) {
    throw Error('Expected one static locale table in ' + tree.fileName);
  }
  const dictionaries = new Map();
  for (const entry of list.elements) {
    if (!ts.isArrayLiteralExpression(entry) || entry.elements.length !== 2) {
      throw Error('Expected a locale and dictionary pair in ' + tree.fileName);
    }
    const [language, dictionary] = entry.elements;
    if (!ts.isStringLiteral(language) || language.text === '__proto__' || dictionaries.has(language.text)
        || !ts.isObjectLiteralExpression(dictionary)) {
      throw Error('Invalid locale table entry in ' + tree.fileName);
    }
    const messages = new Map();
    for (const property of dictionary.properties) {
      if (!ts.isPropertyAssignment(property) || !ts.isStringLiteral(property.name) || property.name.text === '__proto__'
          || !ts.isStringLiteralLike(property.initializer) || messages.has(property.name.text)) {
        throw Error('Invalid static locale message in ' + tree.fileName);
      }
      messages.set(property.name.text, property.initializer.text);
    }
    dictionaries.set(language.text, Object.fromEntries(messages));
  }
  if (!dictionaries.has('en')) throw Error('Missing fallback dictionary in ' + tree.fileName);
  return 'export default ' + JSON.stringify(Object.fromEntries(dictionaries), null, 2) + ';\n';
}
