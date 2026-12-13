import ts from 'typescript';
import {createHash} from 'node:crypto';
import {rustString} from './contracts.mjs';

export const startupBoundarySource='packages/boot/app-boot/src/index.ts';
export const startupBoundaryTarget='runtime/src/desktop_backend/error/startup_boundary_contract.rs';

export function startupBoundary(raw) {
  const source=ts.createSourceFile(startupBoundarySource,raw.toString(),ts.ScriptTarget.Latest,true);
  const printer=ts.createPrinter({removeComments:true});
  function need(value, label) {
    if (!value) throw Error('Unsupported boot failure boundary '+label);
    return value;
  }
  const boot=need(!source.parseDiagnostics.length&&source.statements.find(n=>
    ts.isFunctionDeclaration(n)&&n.name?.text==='boot'),'boot');
  const formatter=need(source.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text==='formatActivationError'),'formatter');
  const attempt=need(boot.body?.statements.find(ts.isTryStatement),'try');
  const start=need(boot.body.statements.filter(ts.isVariableStatement)
    .flatMap(n=>[...n.declarationList.declarations]).find(n=>n.name.getText()==='stage')?.initializer,'initial stage');
  const mount=need(attempt.tryBlock.statements.find(n=>ts.isExpressionStatement(n)&&ts.isBinaryExpression(n.expression)&&
    n.expression.left.getText()==='stage')?.expression.right,'mount stage');
  const diagnostic=need(attempt.catchClause?.block,'catch');
  for (const [node,label,pin] of [
    [diagnostic,'cause-chain','3ae4fbc32ca0869cbbd77e53b859169e07887a226ab3f9ab642a88135883ea74'],
    [formatter,'activation-errors','be0c9d555899b376d40a0ddab09c4370cf2601e11838e23c7b778b598b6e373f'],
  ]) {
    const hash=createHash('sha256').update(printer.printNode(ts.EmitHint.Unspecified,node,source)).digest('hex');
    need(hash===pin,label+' '+hash);
  }
  need(ts.isStringLiteral(start)&&ts.isStringLiteral(mount),'stage literals');
  return [
    '// Generated from the pinned app boot failure boundary.',
    'pub(super) const PREPARATION_FAILURE: &str = '+rustString(start.text)+';',
    'pub(super) const PLUGIN_FAILURE: &str = '+rustString(mount.text)+';',
    '',
  ].join('\n');
}
