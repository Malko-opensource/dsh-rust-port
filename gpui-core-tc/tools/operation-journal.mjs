import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const operationJournalSources = ['apps/desktop/src/operation-journal.ts','apps/desktop/src/main.ts'];
export const operationJournalTarget = 'runtime/src/operation_history/journal_contract.rs';

export function operationJournalContract(sources) {
  function need(value, description) {
    if (!value) throw Error('Unsupported operation journal ' + description);
    return value;
  }
  function all(node, predicate) {
    const matches = [];
    function visit(current) {
      if (predicate(current)) matches.push(current);
      ts.forEachChild(current, visit);
    }
    visit(node);
    return matches;
  }
  function integer(node) {
    if (ts.isNumericLiteral(node)) return Number(node.text);
    need(ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.AsteriskToken, 'numeric expression');
    return integer(node.left) * integer(node.right);
  }
  const [writer,main] = operationJournalSources.map(path => {
    const tree = ts.createSourceFile(path, need(sources.get(path),path).toString(), ts.ScriptTarget.Latest, true);
    return need(!tree.parseDiagnostics.length && tree,path);
  });
  const klass = need(writer.statements.find(n=>ts.isClassDeclaration(n)&&n.name?.text==='OperationJournal'),'class');
  const functions = new Map(klass.members.map(member=>[member.name?.getText() ?? 'constructor',member]));
  const fields = [
    ['constructor',['Number.isSafeInteger(value) && value > 0','limits.recordBytes > limits.segmentBytes','limits.recordBytes > limits.queuedBytes']],
    ['enqueue',["record + '\\n'",'Buffer.byteLength(line)','this.closed || this.disabled','bytes > this.limits.recordBytes',
      'bytes + this.queuedBytes > this.limits.queuedBytes','/[\\r\\n]/u.test(record)','this.queue.push(line)']],
    ['close',['this.closed = true','while (this.writing !== undefined) await this.writing']],
    ['drain',['while (this.writing !== undefined) await this.writing','this.disabled = true','this.abort.abort()']],
    ['writeQueue',["writeFile(current, '', { mode: 0o600 })",'size + bytes > this.limits.segmentBytes','rename(current, previous)',
      "flag: 'a', mode: 0o600, signal: this.abort.signal",'this.failed += this.queue.length']],
    ['prepareSegments',["open(current, 'r+')","open(current, 'wx+', 0o600)",'await handle.truncate(0)','lastIndexOf(10) + 1']],
  ];
  for (const [name, clauses] of fields) {
    const body = need(functions.get(name)?.body,name).getText().replace(/\s+/gu,' ');
    for (const clause of clauses) need(body.includes(clause),name+' '+clause);
  }
  const construction = all(main,n=>ts.isNewExpression(n)&&n.expression.getText()==='OperationJournal');
  need(construction.length===1,'owner construction');
  const [directory,limits] = construction[0].arguments;
  need(ts.isCallExpression(directory)&&directory.expression.getText()==='join'&&
    directory.arguments[0].getText()==="app.getPath('userData')"&&ts.isStringLiteral(directory.arguments[1]),'owner path');
  need(ts.isObjectLiteralExpression(limits),'owner limits');
  const entries = new Map(limits.properties.filter(ts.isPropertyAssignment).map(n=>[n.name.getText(),integer(n.initializer)]));
  need(entries.size===3,'limit fields');
  const waits = all(main,n=>ts.isCallExpression(n)&&n.expression.getText()==='operationJournal?.drain')
    .map(n=>integer(n.arguments[0]));
  need(waits.length===4&&waits.every(value=>value===waits[0]),'drain calls');
  function limit(value, name) {
    return need(Number.isSafeInteger(value)&&value>0&&value,name);
  }
  function rangeError(method) {
    const calls = all(functions.get(method),n=>ts.isNewExpression(n)&&n.expression.getText()==='RangeError');
    return need(calls.length===1&&ts.isStringLiteral(calls[0].arguments[0])&&calls[0].arguments[0].text,method+' error');
  }
  return [
    '// Generated from the pinned operation journal and its Desktop owner.',
    'pub(crate) const DIRECTORY: &str = '+rustString(directory.arguments[1].text)+';',
    'pub(crate) const DRAIN_MS: u64 = '+limit(waits[0],'drain budget')+';',
    ...[['segmentBytes','SEGMENT_BYTES'],['recordBytes','RECORD_BYTES'],['queuedBytes','QUEUED_BYTES']]
      .map(([key,name])=>'pub(crate) const '+name+': usize = '+limit(entries.get(key),key)+';'),
    'pub(super) const INVALID_LIMITS: &str = '+rustString(rangeError('constructor'))+';',
    'pub(super) const INVALID_DEADLINE: &str = '+rustString(rangeError('drain'))+';',
    '',
  ].join('\n');
}
