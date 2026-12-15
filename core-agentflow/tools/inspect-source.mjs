import ts from 'typescript';

const attachEvents = new Set(['will-attach-webview', 'did-attach-webview']);

function usesElectronGuest(node) {
  if (ts.isJsxOpeningElement(node) || ts.isJsxSelfClosingElement(node)) {
    return ts.isIdentifier(node.tagName) && node.tagName.text === 'webview';
  }
  if (!ts.isCallExpression(node)) return false;
  const [first] = node.arguments;
  if (!first || !ts.isStringLiteralLike(first)) return false;
  const callee = node.expression;
  let name;
  if (ts.isPropertyAccessExpression(callee)) name = callee.name.text;
  else if (ts.isElementAccessExpression(callee) && ts.isStringLiteralLike(callee.argumentExpression)) name = callee.argumentExpression.text;
  else if (ts.isIdentifier(callee)) name = callee.text;
  if (first.text === 'webview') return name === 'createElement';
  return attachEvents.has(first.text) && ['on', 'once', 'addListener', 'prependListener'].includes(name);
}

// Record concrete source facts; they guide the next rule without declaring equivalence.
export function inspectSource(path, text) {
  const kind = path.endsWith('.tsx') ? ts.ScriptKind.TSX : ts.ScriptKind.TS;
  const tree = ts.createSourceFile(path, text, ts.ScriptTarget.Latest, false, kind);
  const imports = { typeOnly: 0, staticValue: 0, dynamic: 0 };
  const flags = new Set();
  const exportedTypes = tree.statements.some(node => (ts.isTypeAliasDeclaration(node) || ts.isInterfaceDeclaration(node))
    && node.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword)
    || ts.isExportDeclaration(node) && (node.isTypeOnly || node.exportClause?.elements?.some(item => item.isTypeOnly)));
  function walk(node) {
    if (ts.isImportDeclaration(node) || (ts.isExportDeclaration(node) && node.moduleSpecifier)) {
      const typeOnly = ts.isImportDeclaration(node) ? node.importClause?.isTypeOnly : node.isTypeOnly;
      if (typeOnly) imports.typeOnly++;
      else imports.staticValue++;
      const name = node.moduleSpecifier.text;
      if (!typeOnly && ['node:path','node:path/posix','node:path/win32'].includes(name)) flags.add('node-path');
      if (name === 'electron' || name.startsWith('electron/')) flags.add('electron');
      if (name === 'react' || name.startsWith('react/') || name === 'react-dom' || name.startsWith('react-dom/')) flags.add('react');
    }
    if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword) imports.dynamic++;
    if (usesElectronGuest(node)) flags.add('electron-webview-guest');
    if (ts.isAwaitExpression(node) || node.kind === ts.SyntaxKind.AsyncKeyword) flags.add('async');
    if (ts.isJsxElement(node) || ts.isJsxSelfClosingElement(node) || ts.isJsxFragment(node)) flags.add('jsx');
    if ([ts.SyntaxKind.NumberKeyword, ts.SyntaxKind.NullKeyword, ts.SyntaxKind.UndefinedKeyword].includes(node.kind)) flags.add('number-or-missing');
    ts.forEachChild(node, walk);
  }
  walk(tree);
  return { imports, exportedTypes, flags: [...flags].sort(), syntaxDiagnostics: tree.parseDiagnostics.length };
}
