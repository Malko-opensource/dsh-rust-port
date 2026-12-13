import ts from 'typescript';

export function brandTypes(path, source) {
  if (!source.includes('@deepseek-ai/dsh-brand')) return;
  const tree = ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true);
  if (tree.parseDiagnostics.length) return;
  const imported = new Map(), helpers = new Map();
  for (const item of tree.statements) {
    if (!ts.isImportDeclaration(item) || item.moduleSpecifier.text !== '@deepseek-ai/dsh-brand') continue;
    const bindings = item.importClause?.namedBindings;
    if (bindings && ts.isNamedImports(bindings)) for (const e of bindings.elements) {
      const source = (e.propertyName ?? e.name).text;
      if (source === 'Branded' || source === 'BrandedNumber') imported.set(e.name.text, source);
      if (!item.importClause.isTypeOnly && !e.isTypeOnly && ['brandString','brandNumber'].includes(source)) helpers.set(e.name.text,source);
    }
  }
  const types = [];
  for (const item of tree.statements) {
    if (!ts.isTypeAliasDeclaration(item) || item.typeParameters || !item.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)
      || !ts.isTypeReferenceNode(item.type) || !ts.isIdentifier(item.type.typeName)) continue;
    const underlying = imported.get(item.type.typeName.text);
    const args = item.type.typeArguments;
    if (!underlying || args?.length !== 1 || !ts.isLiteralTypeNode(args[0]) || !ts.isStringLiteral(args[0].literal)) continue;
    const label = args[0].literal.text, name = item.name.text;
    if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(label) || !/^[A-Za-z_][A-Za-z0-9_]*$/.test(name)) continue;
    types.push({ name, label, primitive:underlying === 'Branded' ? 'String':'Number' });
  }
  if (!types.length) return;
  const local = new Map(types.map(t => [t.name,t]));
  const functions = [];
  let whole = true;
  for (const stmt of tree.statements) {
    if (ts.isImportDeclaration(stmt) && (stmt.importClause?.isTypeOnly || stmt.moduleSpecifier.text === '@deepseek-ai/dsh-brand')) continue;
    if (ts.isTypeAliasDeclaration(stmt) && local.has(stmt.name.text)) continue;
    if (!ts.isFunctionDeclaration(stmt) || !stmt.name || !/^[A-Za-z_][A-Za-z0-9_]*$/.test(stmt.name.text)
      || stmt.modifiers?.length !== 1 || stmt.modifiers[0].kind !== ts.SyntaxKind.ExportKeyword || stmt.typeParameters
      || stmt.asteriskToken || stmt.parameters.length !== 1 || stmt.body?.statements.length !== 1
      || !stmt.type || !ts.isTypeReferenceNode(stmt.type) || !ts.isIdentifier(stmt.type.typeName) || stmt.type.typeArguments) { whole = false; continue; }
    const target = local.get(stmt.type.typeName.text);
    const param = stmt.parameters[0], ret = stmt.body.statements[0];
    if (!target || param.initializer || param.dotDotDotToken || param.questionToken || param.modifiers
      || !ts.isIdentifier(param.name) || param.type?.kind !== (target.primitive === 'String' ? ts.SyntaxKind.StringKeyword : ts.SyntaxKind.NumberKeyword)
      || !ts.isReturnStatement(ret) || !ret.expression) { whole=false; continue; }
    const e = ret.expression;
    const cast = ts.isAsExpression(e) && ts.isIdentifier(e.expression) && e.expression.text === param.name.text
      && ts.isTypeReferenceNode(e.type) && ts.isIdentifier(e.type.typeName) && e.type.typeName.text === target.name && !e.type.typeArguments;
    const helper = ts.isCallExpression(e) && ts.isIdentifier(e.expression) && e.expression.text !== param.name.text
      && helpers.get(e.expression.text) === 'brand' + target.primitive && e.arguments.length === 1 && ts.isIdentifier(e.arguments[0])
      && e.arguments[0].text === param.name.text;
    if (!cast && !helper) { whole=false; continue; }
    functions.push({name:stmt.name.text, returns:target.name, primitive:target.primitive});
  }
  return {types,functions,whole};
}
