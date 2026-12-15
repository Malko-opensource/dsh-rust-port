import ts from 'typescript';
import { rustString } from './contracts.mjs';

export const directorySource = 'packages/api/workspace-controller/src/default-directory.ts';
export const controllerSource = 'packages/api/workspace-controller/src/index.ts';

function only(nodes, what) {
  if (nodes.length !== 1) throw Error('Expected a single ' + what);
  return nodes[0];
}

function descendants(root, predicate) {
  const found = [];
  function visit(node) {
    if (predicate(node)) found.push(node);
    ts.forEachChild(node, visit);
  }
  visit(root);
  return found;
}

function constantText(node) {
  if (ts.isStringLiteral(node)) return node.text;
  if (ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.PlusToken) {
    return constantText(node.left) + constantText(node.right);
  }
  throw Error('Documents lookup requires literal argv');
}

export function directoryContract(sources) {
  function tree(path) {
    const tree = ts.createSourceFile(path, sources.get(path).toString(), ts.ScriptTarget.Latest, true);
    if (tree.parseDiagnostics.length) throw Error('Invalid source ' + path);
    return tree;
  }
  const directory = tree(directorySource);
  const fn = only(directory.statements.filter(n => ts.isFunctionDeclaration(n) && n.name.text === 'defaultWorkspaceDirectory'), 'directory resolver');
  const selection = only(descendants(fn, ts.isSwitchStatement), 'platform switch');
  if (selection.expression.getText() !== 'platform') throw Error('Unknown Documents switch');
  const cases = selection.caseBlock.clauses.filter(ts.isCaseClause);
  const platforms = cases.map(c => constantText(c.expression));
  if (platforms.slice().sort().join() !== 'darwin,linux,win32') throw Error('Review supported Documents platforms');
  const arms = cases.map((arm, i) => {
    const [assignment, end] = arm.statements;
    if (arm.statements.length !== 2 || !ts.isBreakStatement(end) || !ts.isExpressionStatement(assignment) ||
        !ts.isParenthesizedExpression(assignment.expression)) throw Error('Unknown Documents command branch');
    const assign = assignment.expression.expression;
    if (!ts.isBinaryExpression(assign) || assign.operatorToken.kind !== ts.SyntaxKind.EqualsToken ||
        !ts.isObjectLiteralExpression(assign.left) || assign.left.properties.length !== 1 ||
        !ts.isShorthandPropertyAssignment(assign.left.properties[0]) || assign.left.properties[0].name.text !== 'stdout' ||
        !ts.isAwaitExpression(assign.right)) throw Error('Unknown Documents output');
    const call = assign.right.expression;
    if (!ts.isCallExpression(call) || call.expression.getText() !== 'run' || call.arguments.length !== 4 ||
        !ts.isArrayLiteralExpression(call.arguments[1]) || call.arguments[2].getText() !== 'signal' ||
        constantText(call.arguments[3]) !== 'hidden') throw Error('Unknown Documents invocation');
    const args = call.arguments[1].elements.map(arg => rustString(constantText(arg)));
    return '        ' + rustString(platforms[i]) + ' => Some((' + rustString(constantText(call.arguments[0])) +
      ', &[' + args.join(', ') + '])),';
  });
  const ret = fn.body.statements.at(-1)?.expression;
  if (!ret || !ts.isCallExpression(ret) || ret.expression.getText() !== 'paths.join' || ret.arguments.length !== 3 ||
      ret.arguments[0].getText() !== 'directory' || ret.arguments[2].getText() !== 'DEFAULT_WORKSPACE_DIRECTORY') throw Error('Unknown Documents path');
  const folder = constantText(ret.arguments[1]);
  if (!folder || /[\\/]/u.test(folder) || folder === '.' || folder === '..') throw Error('Review Documents directory suffix');

  return ['// Generated from the pinned system Documents resolver.',
    'pub const PRODUCT_DIRECTORY: &str = ' + rustString(folder) + ';',
    "pub fn lookup(platform: &str) -> Option<(&'static str, &'static [&'static str])> {",
    '    match platform {', ...arms, '        _ => None,', '    }', '}', ''].join('\n');
}

