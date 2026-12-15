import ts from 'typescript';
import { browserModule } from './browser-declarations.mjs';

// A Svelte action owns one instance for the lifetime of one DOM row. Accept
// only ref cells, a memoized resource, and its returned cleanup callback.
export function browserHook(tree, binding, packages, lock) {
  const reject = () => { throw Error('Unsupported hook lifecycle: ' + tree.fileName); };
  const hooks = new Set(), imports = [];
  let owner;
  for (const node of tree.statements) {
    if (ts.isImportDeclaration(node)) {
      if (node.moduleSpecifier.text !== 'react') { imports.push(node.getText(tree)); continue; }
      if (node.importClause?.isTypeOnly) continue;
      const names = node.importClause?.namedBindings;
      if (!names || !ts.isNamedImports(names) || node.importClause.name) reject();
      for (const item of names.elements) {
        if (item.propertyName || !['useEffect','useMemo','useRef'].includes(item.name.text)) reject();
        hooks.add(item.name.text);
      }
    } else if (!owner && ts.isFunctionDeclaration(node) && node.name?.text === binding.name && node.body &&
        node.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword)) owner = node;
    else reject();
  }
  if (hooks.size !== 3 || !owner || owner.parameters.some(p => !ts.isIdentifier(p.name) || p.initializer || p.dotDotDotToken)) reject();
  const allowed = new Set(owner.parameters.map(p => p.name.text));
  const body = [...owner.body.statements];
  const returned = body.pop(), cleanup = body.pop(), memo = body.pop();
  function declaration(node, name) {
    if (!node || !ts.isVariableStatement(node) || !(node.declarationList.flags & ts.NodeFlags.Const) ||
        node.declarationList.declarations.length !== 1) reject();
    const def = node.declarationList.declarations[0], call = def.initializer;
    if (!ts.isIdentifier(def.name) || !call || !ts.isCallExpression(call) || !ts.isIdentifier(call.expression) || call.expression.text !== name) reject();
    return {id:def.name.text, args:call.arguments};
  }
  function arrow(node) {return node && ts.isArrowFunction(node) && !node.parameters.length && !node.modifiers;}
  const lines = [];
  for (const ref of body) {
    const {id,args} = declaration(ref, 'useRef');
    if (args.length !== 1 || ![ts.SyntaxKind.NullKeyword,ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.NumericLiteral,ts.SyntaxKind.StringLiteral].includes(args[0].kind)) reject();
    lines.push('const ' + id + ' = {current: ' + args[0].getText(tree) + '};');
  }
  const {id, args} = declaration(memo, 'useMemo');
  if (!arrow(args[0]) || args.length !== 2 || !ts.isArrayLiteralExpression(args[1]) ||
      args[1].elements.length !== allowed.size || new Set(args[1].elements.map(p => p.getText(tree))).size !== allowed.size ||
      args[1].elements.some(p => !ts.isIdentifier(p) || !allowed.has(p.text))) reject();
  if (!cleanup || !ts.isExpressionStatement(cleanup) || !ts.isCallExpression(cleanup.expression)) reject();
  const effect = cleanup.expression, [setup, dependencies] = effect.arguments;
  if (!ts.isIdentifier(effect.expression) || effect.expression.text !== 'useEffect' || effect.arguments.length !== 2 ||
      !arrow(setup) || !arrow(setup.body) || !ts.isArrayLiteralExpression(dependencies) ||
      dependencies.elements.length !== 1 || dependencies.elements[0].getText(tree) !== id ||
      !returned || !ts.isReturnStatement(returned) || returned.expression?.getText(tree) !== id) reject();
  function nested(node) {
    if (ts.isIdentifier(node) && hooks.has(node.text)) reject();
    ts.forEachChild(node, nested);
  }
  nested(args[0]); nested(setup.body);
  lines.push('const ' + id + ' = (' + args[0].getText(tree) + ')();', 'return {value:' + id + ', dispose:' + setup.body.getText(tree) + '};');
  const source = [...imports, 'export function ' + binding.factory + '(' + [...allowed].join(', ') + ') {', ...lines, '}'].join('\n');
  return browserModule(ts.createSourceFile(tree.fileName, source, ts.ScriptTarget.Latest, true), binding, packages, lock);
}
