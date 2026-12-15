import ts from 'typescript';
import {createHash} from 'node:crypto';
import {clientValueSource} from './client-values.mjs';
import {wireModuleId} from './wire-catalog.mjs';

export const sessionOutputPath = 'packages/terminal/terminal-bash/src/session.ts';
const types = 'packages/terminal/terminal/src/types.ts';
const sessionMethods = ['resetReadinessEvidence','read','onTerminalData','onTerminalEnd','onData','appendOutput'];
const sendMethods = ['append','settle','readOutput'];

export function sessionOutputContract(source) {
  const tree = ts.createSourceFile(sessionOutputPath,source,ts.ScriptTarget.Latest,true);
  const declarations = new Map(tree.statements.map(node => [node.name?.text,node]));
  const members = (owner,names) => names.map(name => {
    const member = declarations.get(owner)?.members.find(node => node.name?.getText(tree) === name);
    if (!member) throw Error('Missing terminal session member '+owner+'.'+name);
    return member;
  });
  const selected = [...members('LocalPtySession',sessionMethods),...members('LocalSendOperation',sendMethods)];
  const tail = declarations.get('utf8Tail'), buffer = declarations.get('BoundedTextBuffer');
  if (tree.parseDiagnostics.length || !tail || !buffer) throw Error('Missing terminal retention declarations');
  const shape = [tail.getText(tree),buffer.getText(tree),'class Output {',...selected.map(node=>node.getText(tree)),'}'].join('\n');
  const fingerprint = createHash('sha256').update(clientValueSource(shape)).digest('hex');
  if (fingerprint !== '69954607ec4e295c2006c63f4c4e1ced2b2055b78b60d45d8f676a6aea77aa9c') throw Error('Unreviewed terminal retention contract '+fingerprint);
  const read = selected[sessionMethods.indexOf('read')];
  const defaults = new Map(), errors=[];
  for (const statement of read.body.statements) {
    if (ts.isVariableStatement(statement)) for(const decl of statement.declarationList.declarations) {
      if (decl.initializer && ts.isBinaryExpression(decl.initializer) &&
          decl.initializer.operatorToken.kind===ts.SyntaxKind.QuestionQuestionToken &&
          ts.isNumericLiteral(decl.initializer.right)) defaults.set(decl.name.getText(tree),decl.initializer.right.text);
    }
    if (ts.isIfStatement(statement) && ts.isThrowStatement(statement.thenStatement)) {
      const arg=statement.thenStatement.expression.arguments?.[0];
      if (!arg || !ts.isStringLiteral(arg)) throw Error('Missing terminal read error text');
      errors.push(arg.text);
    }
  }
  const coalesce = tree.statements.filter(ts.isVariableStatement).flatMap(stmt=>[...stmt.declarationList.declarations])
    .find(node=>node.name.getText(tree)==='COALESCED_CHUNK_UNITS')?.initializer;
  if (!coalesce || !ts.isNumericLiteral(coalesce) || !defaults.has('count') || !defaults.has('offset') || errors.length!==2)
    throw Error('Missing terminal retention defaults');
  return [
    'pub use crate::wire_records::'+wireModuleId(types)+'::{T_TerminalReadRequest as ReadRequest, T_TerminalReadResult as ReadResult, T_TerminalSendRead as SendRead};',
    'const CHUNK_UNITS: usize = '+coalesce.text+';',
    'const DEFAULT_OFFSET: f64 = '+defaults.get('offset')+'.0;',
    'const DEFAULT_COUNT: f64 = '+defaults.get('count')+'.0;',
    'const OFFSET_ERROR: &str = '+JSON.stringify(errors[0])+';',
    'const COUNT_ERROR: &str = '+JSON.stringify(errors[1])+';',
    '',
  ].join('\n');
}
