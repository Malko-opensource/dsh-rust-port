import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const configurationPath = 'apps/desktop/src/update-configuration.ts';

export function configurationFailureContract(sources) {
  const file = ts.createSourceFile(configurationPath, sources.get(configurationPath).toString(), ts.ScriptTarget.Latest, true);
  const fn = file.statements.find(n => ts.isFunctionDeclaration(n) && n.name?.text === 'configurationFailure');
  const [binding, guard, otherwise, ...extra] = fn?.body?.statements ?? [];
  if (file.parseDiagnostics.length || extra.length || binding?.declarationList?.declarations[0]?.initializer?.getText(file) !== 'error.problem'
      || !guard || !ts.isIfStatement(guard) || guard.elseStatement || !ts.isReturnStatement(guard.thenStatement)
      || !otherwise || !ts.isReturnStatement(otherwise)) throw Error('Unknown settings failure branches');
  const fields = {kind:'Some(kind)', reason:'reason', field:'field'};
  function condition(node) {
    if (!ts.isBinaryExpression(node)) throw Error('Unexpected settings failure predicate');
    const op = node.operatorToken.kind;
    if (op === ts.SyntaxKind.AmpersandAmpersandToken) return '(' + condition(node.left) + ' && ' + condition(node.right) + ')';
    if (![ts.SyntaxKind.EqualsEqualsEqualsToken,ts.SyntaxKind.ExclamationEqualsEqualsToken].includes(op)
        || !ts.isPropertyAccessExpression(node.left) || node.left.expression.getText(file) !== 'problem'
        || !Object.hasOwn(fields,node.left.name.text) || !ts.isStringLiteral(node.right)) throw Error('Unmapped settings error comparison');
    return fields[node.left.name.text] + (op===ts.SyntaxKind.EqualsEqualsEqualsToken ? ' == ' : ' != ') + 'Some(' + rustString(node.right.text) + ')';
  }
  function decision(expr) {
    if (ts.isStringLiteral(expr)) return rustString(expr.text);
    if (ts.isConditionalExpression(expr)) return 'if ' + condition(expr.condition) + ' { ' + decision(expr.whenTrue) + ' } else { ' + decision(expr.whenFalse) + ' }';
    throw Error('Unexpected settings failure result');
  }
  return "pub fn configuration_failure(kind:&str,reason:Option<&str>,field:Option<&str>)->&'static str{\n"
    + '    if ' + condition(guard.expression) + ' {return ' + decision(guard.thenStatement.expression) + ';}\n    '
    + decision(otherwise.expression) + '\n}\n';
}

