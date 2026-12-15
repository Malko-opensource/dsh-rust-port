import ts from 'typescript';

export function atomicPolicy(source) {
  const tree = ts.createSourceFile('atomic-write.ts', source, ts.ScriptTarget.Latest, true);
  const declarations = new Map();
  for (const item of tree.statements.filter(ts.isVariableStatement)) {
    if (!(item.declarationList.flags & ts.NodeFlags.Const)) continue;
    for (const decl of item.declarationList.declarations) declarations.set(decl.name.getText(tree),decl.initializer);
  }
  const names = ['WINDOWS_RENAME_RETRY_INITIAL_MS','WINDOWS_RENAME_RETRY_MAX_MS','WINDOWS_RENAME_RETRY_LIMIT','LOCK_RETRY_INITIAL_MS','LOCK_RETRY_MAX_MS','DEFAULT_LOCK_WAIT_MS'];
  const lines = ['// Generated from the pinned atomic file writer.'];
  for (const name of names) {
    const node = declarations.get(name);
    if (!node || !ts.isNumericLiteral(node) || !Number.isSafeInteger(Number(node.text)) || Number(node.text) <= 0) throw Error('invalid atomic policy ' + name);
    lines.push('pub(super) const ' + name + ': u64 = ' + node.text + ';');
  }
  const codes = declarations.get('WINDOWS_TRANSIENT_RENAME_ERRORS');
  const elements = codes && ts.isNewExpression(codes) && codes.expression.getText(tree)==='Set'
    && codes.arguments?.length === 1 && ts.isArrayLiteralExpression(codes.arguments[0]) && codes.arguments[0].elements;
  if (!elements || !elements.length || !elements.every(e => ts.isStringLiteral(e) && /^[A-Z]+$/.test(e.text))) throw Error('invalid transient rename error set');
  lines.push('#[cfg(windows)]','pub(super) const WINDOWS_TRANSIENT_RENAME_ERRORS: &[&str] = &[' + elements.map(e=>JSON.stringify(e.text)).join(', ') + '];','');
  return lines.join('\n');
}
