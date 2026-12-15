import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const desktopMainFailureSource = 'apps/desktop/src/main.ts';
export const desktopMainFailureTarget = 'desktop-core/src/main_failure_contract.rs';

function normalized(source) {
  const tree = ts.createSourceFile('failure.ts', source, ts.ScriptTarget.Latest, true);
  return ts.createPrinter({removeComments:true}).printFile(tree);

}

export function desktopMainFailureContract(bytes) {
  const file = ts.createSourceFile(desktopMainFailureSource, bytes.toString(), ts.ScriptTarget.Latest, true);
  const tails = file.statements.filter(node => ts.isIfStatement(node) && node.expression.getText() === 'ownsDesktopInstance');
  const statement = tails[0]?.thenStatement;
  const expression = statement?.expression;
  const chain = expression && ts.isVoidExpression(expression) ? expression.expression : undefined;
  if (file.parseDiagnostics.length || tails.length !== 1 || !chain || !ts.isCallExpression(chain) ||
      !ts.isPropertyAccessExpression(chain.expression) || chain.expression.name.text !== 'catch') {
    throw Error('Missing desktop startup failure handler');
  }
  const recovery = chain.expression.expression;
  const fallback = chain.arguments[0];
  const first = recovery?.arguments?.[0]?.body?.statements;
  if (!first || first.length !== 5 || !fallback?.body || !ts.isBlock(fallback.body)) {
    throw Error('Unsupported desktop startup failure handlers');
  }
  const env = first[2].declarationList?.declarations[0]?.initializer;
  if (!env || !ts.isPropertyAccessExpression(env) || env.expression.getText() !== 'process.env') {
    throw Error('Missing desktop startup diagnostic path');
  }
  const expected = [
    'const message = error instanceof Error ? error.message : String(error)',
    'console.error(error)',
    'const diagnosticFile = process.env.' + env.name.text,
    'if (diagnosticFile !== undefined) { await writeFile(diagnosticFile, `'+
      '${error instanceof Error ? error.stack ?? message : message}\\n`).catch(() => undefined) }',
    "reportFatal(error, 'main')",
  ];
  // The optional write settles before recovery; its own I/O failure stays in this handler.
  if (first.some((node, i) => normalized(node.getText()) !== normalized(expected[i]))) {
    throw Error('Unmapped desktop startup diagnostic flow');
  }
  const last = fallback.body.statements;
  const exit = last.at(-1)?.expression;
  const status = exit?.arguments?.[0];
  if (last.length !== 4 || !status || !ts.isNumericLiteral(status) || exit.expression.getText() !== 'app.exit' ||
      normalized(last.slice(0,-1).map(n=>n.getText()).join('\n')) !== normalized('console.error(error)\nshuttingDown = true\nawait stopOperationReports()')) {
    throw Error('Unmapped desktop startup fallback');
  }
  return [
    'pub(super) const DIAGNOSTIC_FILE: &str = '+rustString(env.name.text)+';',
    'pub(super) const EXIT_CODE: i32 = '+status.text+';',
    '',
  ].join('\n');
}
