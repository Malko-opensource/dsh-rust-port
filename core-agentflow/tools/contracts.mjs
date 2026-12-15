import ts from 'typescript';

const plainName = /^[A-Za-z_][A-Za-z0-9_]*$/;
const exported = n => n.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword);
export const rustString = s => '"' + [...s].map(c => c === '"' || c === '\\' ? '\\' + c
  : c.codePointAt(0) < 32 || c.codePointAt(0) === 127 ? '\\u{' + c.codePointAt(0).toString(16) + '}' : c).join('') + '"';

export function contracts(path, source) {
  const tree = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true);
  if (tree.parseDiagnostics.length || !ts.isExternalModule(tree)) return;
  const literals = new Map(), tuples = new Map(), aliases = new Map();
  for (const statement of tree.statements) {
    if (ts.isTypeAliasDeclaration(statement) && !statement.typeParameters) aliases.set(statement.name.text, statement.type);
    if (!ts.isVariableStatement(statement) || (statement.declarationList.flags & ts.NodeFlags.BlockScoped) !== ts.NodeFlags.Const) continue;
    for (const decl of statement.declarationList.declarations) {
      if (decl.type || !decl.initializer || !ts.isIdentifier(decl.name)) continue;
      let object = decl.initializer;
      let frozenType = false;
      while (ts.isParenthesizedExpression(object) || ts.isSatisfiesExpression(object) ||
          (ts.isAsExpression(object) || ts.isTypeAssertionExpression(object)) && object.type.getText(tree) === 'const') {
        if (ts.isAsExpression(object) || ts.isTypeAssertionExpression(object)) frozenType = true;
        object = object.expression;
      }
      if (frozenType && ts.isArrayLiteralExpression(object)) {
        const parts = object.elements.map(item => {
          if (ts.isStringLiteralLike(item)) return [item.text];
          if (ts.isSpreadElement(item) && ts.isIdentifier(item.expression)) return tuples.get(item.expression.text);
        });
        if (parts.every(Array.isArray)) tuples.set(decl.name.text, parts.flat());
      }
      if (!ts.isObjectLiteralExpression(object) || !object.properties.every(p => ts.isPropertyAssignment(p)
          && (ts.isIdentifier(p.name) || ts.isStringLiteral(p.name)) && p.name.text !== '__proto__')) continue;
      literals.set(decl.name.text, object.properties.map(p => p.name.text));
    }
  }
  function domain(type, stack = new Set()) {
    if (stack.has(type)) return;
    const next = new Set([...stack, type]);
    if (ts.isParenthesizedTypeNode(type)) return domain(type.type, next);
    if (ts.isLiteralTypeNode(type) && ts.isStringLiteral(type.literal)) return [type.literal.text];
    if (ts.isUnionTypeNode(type)) {
      const branches = type.types.map(t => domain(t, next));
      if (branches.every(Boolean)) return branches.flat();
    }
    if (ts.isTypeReferenceNode(type) && !type.typeArguments && ts.isIdentifier(type.typeName)) {
      const target = aliases.get(type.typeName.text);
      if (target) return domain(target, next);
    }
    if (ts.isIndexedAccessTypeNode(type) && type.indexType.kind === ts.SyntaxKind.NumberKeyword) {
      let object = type.objectType;
      while (ts.isParenthesizedTypeNode(object)) object = object.type;
      if (ts.isTypeQueryNode(object) && ts.isIdentifier(object.exprName)) return tuples.get(object.exprName.text);
    }
    if (ts.isTypeOperatorNode(type) && type.operator === ts.SyntaxKind.KeyOfKeyword && ts.isTypeQueryNode(type.type)
      && ts.isIdentifier(type.type.exprName)) return literals.get(type.type.exprName.text);
  }
  const items = [];
  let otherTypes = false;
  for (const node of tree.statements) {
    if (ts.isExportDeclaration(node)) { otherTypes = true; continue; }
    if (!exported(node)) continue;
    if (ts.isTypeAliasDeclaration(node) && !node.typeParameters && plainName.test(node.name.text)) {
      const values = [...new Set(domain(node.type))];
      if (values.length && values.every(s => s.isWellFormed())) {
        items.push({ name: node.name.text, values });
        continue;
      }
    }
    if (!ts.isVariableStatement(node) && !ts.isFunctionDeclaration(node)) otherTypes = true;
  }
  if (!items.length) return;
  function render(item) {
    const names = new Set();
    const variants = item.values.map((v,i) => {
      const suffix = v.replace(/[^a-zA-Z0-9]+/g,'_').slice(0,76);
      let name = 'V_' + (suffix || 'empty');
      while (names.has(name)) name += '_' + i;
      names.add(name);
      return { name, raw: rustString(v) };
    });
    const id = 'T_' + item.name;
    return [
      '#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]',
      'pub enum ' + id + ' {',
      ...variants.map(v => '    #[serde(rename = ' + v.raw + ')] ' + v.name + ','),
      '}', 'impl ' + id + " {\n    pub const ALL: &'static [Self] = &[" + variants.map(v => 'Self::' + v.name).join(', ') + "];\n    pub fn as_str(self) -> &'static str {\n        match self {",
      ...variants.map(v => '            Self::' + v.name + ' => ' + v.raw + ','),
      '        }\n    }\n}'
    ].join('\n');
  }
  return {items, otherTypes, code: '#![allow(non_camel_case_types)]\n\n' + items.map(render).join('\n\n') + '\n'};
}
