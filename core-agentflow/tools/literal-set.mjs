import ts from 'typescript';
import { units } from './language.mjs';

// A whole module with only immutable, exported ReadonlySet<string> declarations.
// The emitted slices retain JS Set insertion order and SameValueZero string equality.
export function literalSets(path, source) {
  const tree = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true);
  if (tree.parseDiagnostics.length || !tree.statements.length) return;
  const declarations = [];
  for (const statement of tree.statements) {
    if (!ts.isVariableStatement(statement) || statement.modifiers?.length !== 1 ||
        statement.modifiers[0].kind !== ts.SyntaxKind.ExportKeyword ||
        !(statement.declarationList.flags & ts.NodeFlags.Const)) return;
    for (const decl of statement.declarationList.declarations) {
      if (!ts.isIdentifier(decl.name) || !/^[A-Z][A-Z0-9_]*$/.test(decl.name.text)) return;
      const type = decl.type;
      if (!type || !ts.isTypeReferenceNode(type) || type.typeName.getText(tree) !== 'ReadonlySet' ||
          type.typeArguments?.length !== 1 || type.typeArguments[0].kind !== ts.SyntaxKind.StringKeyword) return;
      const init = decl.initializer;
      if (!init || !ts.isNewExpression(init) || init.expression.getText(tree) !== 'Set' || init.typeArguments ||
          init.arguments?.length !== 1 || !ts.isArrayLiteralExpression(init.arguments[0])) return;
      const list = init.arguments[0].elements;
      if (!list.every(item => ts.isStringLiteral(item) || ts.isNoSubstitutionTemplateLiteral(item))) return;
      const values = [...new Set(list.map(item => item.text))];
      declarations.push({name: decl.name.text, values:values.map(units)});
    }
  }
  if (new Set(declarations.map(d => d.name)).size !== declarations.length) return;
  return declarations;
}

export function literalSetModule(declarations) {
  return declarations.map(({name,values}) =>
    'pub static '+name+': &[&[u16]] = &[\n'+values.map(v => '    &['+v.join(', ')+'],').join('\n')+'\n];\n'
  ).join('\n');
}
