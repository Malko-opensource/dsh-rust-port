import ts from 'typescript';

const unwrap = n => (ts.isParenthesizedExpression(n) || ts.isAsExpression(n) || ts.isSatisfiesExpression(n)) ? unwrap(n.expression) : n;
const hasExport = s => s.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword);
function keyText(node) {
  if (ts.isIdentifier(node)) return node.text;
  if (ts.isStringLiteral(node)) return JSON.stringify(node.text);
  if (ts.isPropertyAccessExpression(node) && !node.questionDotToken) {
    const base = keyText(node.expression);
    if (base) return base + '.' + node.name.text;
  }
}

function mutatesLookup(access) {
  for (let child = access, parent = access.parent; parent; child = parent, parent = parent.parent) {
    if (ts.isParenthesizedExpression(parent) || ts.isAsExpression(parent) || ts.isSatisfiesExpression(parent) ||
        ts.isNonNullExpression(parent) || ts.isTypeAssertionExpression(parent)) continue;
    // A destructuring assignment writes through these intermediate containers.
    if (ts.isObjectLiteralExpression(parent) || ts.isArrayLiteralExpression(parent) ||
        ts.isSpreadAssignment(parent) || ts.isSpreadElement(parent) ||
        ts.isPropertyAssignment(parent) && parent.initializer === child) continue;
    if (ts.isDeleteExpression(parent) || ts.isPostfixUnaryExpression(parent)) return true;
    if (ts.isPrefixUnaryExpression(parent)) return [ts.SyntaxKind.PlusPlusToken, ts.SyntaxKind.MinusMinusToken].includes(parent.operator);
    if (ts.isBinaryExpression(parent) && parent.left === child) {
      return parent.operatorToken.kind >= ts.SyntaxKind.FirstAssignment && parent.operatorToken.kind <= ts.SyntaxKind.LastAssignment;
    }
    return (ts.isForOfStatement(parent) || ts.isForInStatement(parent)) && parent.initializer === child;
  }
  return false;
}

// Use the original Program at each actual lookup: its flow-narrowed domain must
// consist entirely of own keys. An identifier reference outside a read invalidates
// the entire table, including aliases, writes, prototype access and local exports.
export function lookupProofs(tree, checker) {
  const tables = new Map(), results = new Map(), styles = new Map();
  for (const st of tree.statements) {
    if (ts.isImportDeclaration(st) && st.importClause?.name && /\.module\.css$/.test(st.moduleSpecifier.text)) {
      styles.set(checker.getSymbolAtLocation(st.importClause.name),{name:st.importClause.name, immutable:true});
    }
    if (!ts.isVariableStatement(st) || hasExport(st) || !(st.declarationList.flags & ts.NodeFlags.Const)) continue;
    for (const d of st.declarationList.declarations) {
      if (!ts.isIdentifier(d.name) || !d.initializer || d.name.text.startsWith('$')) continue;
      const obj = unwrap(d.initializer);
      if (!ts.isObjectLiteralExpression(obj) || !obj.properties.length) continue;
      if (!obj.properties.every(p => ts.isPropertyAssignment(p) && (ts.isStringLiteral(p.name) || ts.isIdentifier(p.name)) && p.name.text !== '__proto__')) continue;
      const names = new Set(obj.properties.map(p => p.name.text));
      if (names.size !== obj.properties.length) continue;
      const jsx = n => ts.isJsxElement(n) || ts.isJsxFragment(n) || ts.isJsxSelfClosingElement(n);
      const expressions = obj.properties.map(p => unwrap(p.initializer));
      const artwork = expressions.every(jsx);
      if (!artwork && !expressions.every(n => ts.isStringLiteralLike(n) || ts.isNumericLiteral(n) ||
          [ts.SyntaxKind.TrueKeyword, ts.SyntaxKind.FalseKeyword, ts.SyntaxKind.NullKeyword].includes(n.kind) ||
          ts.isIdentifier(n) && n.text === 'undefined' && !checker.getSymbolAtLocation(n)?.declarations?.length ||
          ts.isPropertyAccessExpression(n) && ts.isIdentifier(n.expression) && !Object.hasOwn(Object.prototype,n.name.text))) continue;
      const captures = expressions.filter(ts.isPropertyAccessExpression).map(n => checker.getSymbolAtLocation(n.expression));
      tables.set(checker.getSymbolAtLocation(d.name), {d, names, artwork, captures, uses:new Map(), valid:true});
    }
  }
  if (!tables.size) return results;
  let dynamicScope = false;
  function visit(n) {
    if (ts.isTypeNode(n)) return;
    if (ts.isCallExpression(n) && ts.isIdentifier(unwrap(n.expression)) && unwrap(n.expression).text === 'eval') dynamicScope = true;
    if (ts.isIdentifier(n)) {
      const p = n.parent;
      const id = ts.isShorthandPropertyAssignment(p) ? checker.getShorthandAssignmentValueSymbol(p) :
        ts.isExportSpecifier(p) ? checker.getExportSpecifierLocalTargetSymbol(p) : checker.getSymbolAtLocation(n);
      const style = styles.get(id);
      if (style && style.name !== n) {
        const field = (ts.isPropertyAccessExpression(p) || ts.isElementAccessExpression(p)) && p.expression === n;
        if (!field || mutatesLookup(p)) style.immutable = false;
      }
      const row = tables.get(id);
      if (!row || !row.valid || row.d.name === n) return;
      if (!ts.isElementAccessExpression(p) || p.expression !== n || p.questionDotToken) {row.valid = false;return;}
      const key = keyText(p.argumentExpression);
      const domain = checker.getTypeAtLocation(p.argumentExpression), choices = domain.isUnion() ? domain.types : [domain];
      if (!key || !choices.every(t => t.flags & ts.TypeFlags.StringLiteral && row.names.has(t.value))) {row.valid = false;return;}
      const parent = p.parent;
      if (row.artwork && !(ts.isJsxExpression(parent) && parent.expression === p && (ts.isJsxElement(parent.parent) || ts.isJsxFragment(parent.parent)))) {row.valid = false;return;}
      if (mutatesLookup(p)) row.valid = false;
      const existing = row.uses.get(key) ?? new Set();
      choices.forEach(t => existing.add(t.value));
      row.uses.set(key,existing);
    } else ts.forEachChild(n,visit);
  }
  visit(tree);
  if (dynamicScope) return results;
  for (const row of tables.values()) {
    if (row.valid && row.uses.size && row.captures.every(id => styles.get(id)?.immutable)) {
      results.set(row.d.name.text, {artwork:row.artwork, uses:row.uses});
    }
  }
  return results;
}

export function lookupUse(node,tables,symbol){
  if(!ts.isElementAccessExpression(node)||node.questionDotToken||!ts.isIdentifier(node.expression))return;
  const table=tables.get(symbol(node.expression));
  const keys=table?.evidence.uses.get(keyText(node.argumentExpression));
  if(keys)return {table,keys};
}
