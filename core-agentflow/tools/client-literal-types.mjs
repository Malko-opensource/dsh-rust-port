import ts from 'typescript';
import {constAssertionTypes} from './const-assertion-types.mjs';

// A mutable variable or class field widens primitive literals. A mutable array
// of those literals has their best common element type. No imported value or
// contextual annotation participates in either rule.
function primitive(node) {
  if (ts.isStringLiteralLike(node)) return 'string';
  if (ts.isNumericLiteral(node) || ts.isPrefixUnaryExpression(node) &&
      node.operator===ts.SyntaxKind.MinusToken && ts.isNumericLiteral(node.operand)) return 'number';
  if (node.kind===ts.SyntaxKind.TrueKeyword || node.kind===ts.SyntaxKind.FalseKeyword) return 'boolean';
}
function widenedType(n) {
  if (ts.isArrayLiteralExpression(n) && n.elements.length) {
    const kinds=[...new Set(n.elements.map(primitive))];
    if (kinds.includes(undefined)) return;
    return kinds.length===1?kinds[0]+'[]':'('+kinds.join(' | ')+')[]';
  }
  return primitive(n);
}

export function annotateLiteralDiagnostics(path,source,diagnostics) {
  const tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true);
  if (tree.parseDiagnostics.length) return;
  const edits=new Map(),pending=new Set(diagnostics),assertions=constAssertionTypes(tree,diagnostics);
  function visit(n) {
    const property=ts.isPropertyDeclaration(n) && ts.isClassLike(n.parent) &&
      !n.modifiers?.some(m=>m.kind===ts.SyntaxKind.ReadonlyKeyword||m.kind===ts.SyntaxKind.AccessorKeyword);
    const variable=ts.isVariableDeclaration(n) && ts.isVariableStatement(n.parent.parent) && n.parent.parent.parent===tree;
    if ((property||variable) && ts.isIdentifier(n.name) && n.initializer && !n.type && !n.questionToken && !n.exclamationToken) {
      const value=n.initializer,asserted=variable&&assertions.get(n.name.text),type=asserted||widenedType(value);
      // A top-level primitive const has a literal type. Its existing isolated
      // declaration is already exact, so only annotate an array at that site.
      if (type && (asserted||!variable||ts.isArrayLiteralExpression(value))) {
        for (const d of pending) {
          if (![9010,9012,9017].includes(d.code)) continue;
          const at=d.start;
          if (at!==n.name.getStart(tree) && at!==value.getStart(tree)) continue;
          edits.set(n.name.end,': '+type);
          pending.delete(d);
        }
      }
    }
    ts.forEachChild(n,visit);
  }
  visit(tree);
  if (pending.size || !edits.size) return;
  let result=source;
  for (const [at,type] of [...edits].sort(([a],[b])=>b-a)) result=result.slice(0,at)+type+result.slice(at);
  return result;
}
