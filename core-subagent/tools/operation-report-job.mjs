import ts from 'typescript';

export const reportJobSources = ['apps/desktop/src/operation-report-job.ts',
  'apps/desktop/src/operation-report-worker.ts', 'apps/desktop/src/main.ts'];
export const reportJobTarget = 'desktop/src/operation_report_job_contract.rs';

function requireValue(value, name) {
  if (!value) throw new Error('Unrecognized operation report worker contract: ' + name);
  return value;
}

function collect(owner, predicate) {
  const result = [];
  function visit(node) {
    if (predicate(node)) result.push(node);
    ts.forEachChild(node, visit);
  }
  visit(owner);
  return result;
}

function one(owner, predicate, name) {
  const nodes = collect(owner, predicate);
  requireValue(nodes.length === 1, name);
  return nodes[0];
}

function contains(node, fragments) {
  const text = node.getText().replace(/\s+/g, ' ');
  for (const fragment of fragments) requireValue(text.includes(fragment), fragment);
}

function field(object, key) {
  requireValue(ts.isObjectLiteralExpression(object), 'object containing ' + key);
  return requireValue(object.properties.find(p => ts.isPropertyAssignment(p) && p.name.getText() === key), key).initializer;
}

function integer(node) {
  if (ts.isNumericLiteral(node) && Number.isSafeInteger(Number(node.text))) return Number(node.text);
  if (ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.AsteriskToken)
    return integer(node.left) * integer(node.right);
  throw Error('Unrecognized operation report numeric expression: ' + node.getText());
}

export function reportJobContract(sources) {
  const [job, worker, main] = reportJobSources.map(path => {
    const tree = ts.createSourceFile(path, requireValue(sources.get(path), path).toString(), ts.ScriptTarget.Latest, true);
    requireValue(tree.parseDiagnostics.length === 0, path);
    return tree;
  });
  const fn = (owner, name) => one(owner, n => ts.isFunctionDeclaration(n) && n.name?.text === name, name);
  const call = (owner, name) => one(owner, n => ts.isCallExpression(n) && n.expression.getText() === name, name);
  const run = fn(job, 'runOperationReportJob');
  contains(run, ['!Number.isSafeInteger(timeoutMs)', '!Number.isSafeInteger(cancellationGraceMs)',
    'cancellationGraceMs < 1 || timeoutMs <= cancellationGraceMs',
    'if (signal.aborted) return { appended: false, timedOut: false, cancelled: true }',
    'performance.now() + timeoutMs', 'terminationDeadline - performance.now() - cancellationGraceMs',
    'Math.min(cancellationGraceMs, terminationDeadline - performance.now())', 'if (cancelled) return',
    "worker.postMessage('cancel')", 'worker.terminate().catch(', 'appended = message === true',
    "worker.once('exit',", 'appended: appended && code === 0 && !failed && !cancelled']);
  const resourceLimits = field(one(run, n => ts.isNewExpression(n) && n.expression.getText() === 'Worker', 'Worker').arguments[1], 'resourceLimits');
  contains(worker, ['z.number().int().positive().max(Number.MAX_SAFE_INTEGER)', 'reportPath: z.string()', 'directory: z.string()',
    ...['bytes','recordBytes','records','outputBytes'].map(key => key + ': positive'),
    ...['dropped','failed','repairedSegments','queuedBytes'].map(key => key + ': z.number().int().nonnegative()'),
    'disabled: z.boolean()', '}).nullable()', '}).parse(workerData)', "if (message === 'cancel') cancellation.abort()",
    'appendOperationReport(input.reportPath, input.directory, input.limits, cancellation.signal, input.journal)',
    'parentPort?.postMessage(appended)', 'parentPort?.close()']);
  const persist = fn(main, 'persistCrashReport');
  contains(persist, ['operationHistoryPlanned: !shuttingDown && !operationReportsStopping','void report.then((path)',
    'path !== undefined && operationReportJob === undefined && !shuttingDown && !operationReportsStopping',
    'journal: operationJournal?.status() ?? null', 'void operationReportJob.finally(']);
  const [input, deadlines] = call(persist, 'runOperationReportJob').arguments;
  const directory = field(input, 'directory');
  requireValue(ts.isCallExpression(directory) && directory.expression.getText() === 'join' &&
    directory.arguments[0].getText() === "app.getPath('userData')" && ts.isStringLiteral(directory.arguments[1]), 'report directory');
  contains(fn(main, 'stopOperationReports'), ['operationReportStop ??= waitForOperationReports()', 'return operationReportStop']);
  const wait = fn(main, 'waitForOperationReports');
  contains(wait, ['operationReportsStopping = true', 'operationReportAbort?.abort()', 'if (job === undefined) return',
    'Promise.race([job.then(() => true)', 'if (!exited) console.error(']);
  const constants = [];
  const number = (key, type, node) => {
    const value = integer(node);
    requireValue(value > 0 && Number.isSafeInteger(value), key);
    constants.push('pub(super) const ' + key + ': ' + type + ' = ' + value + (type === 'f64' ? '.0' : '') + ';');
    return value;
  };
  const timeout = number('TIMEOUT_MS', 'u64', field(deadlines, 'timeoutMs'));
  const grace = number('CLEANUP_MS', 'u64', field(deadlines, 'cancellationGraceMs'));
  requireValue(timeout > grace, 'deadline ordering');
  number('SHUTDOWN_WAIT_MS', 'u64', call(wait, 'setTimeout').arguments[1]);
  for (const [key, name] of [['maxOldGenerationSizeMb','OLD_MB'],['maxYoungGenerationSizeMb','YOUNG_MB'],['stackSizeMb','STACK_MB']])
    number(name, 'usize', field(resourceLimits, key));
  for (const [key, name] of [['bytes','BYTES'],['records','RECORDS'],['recordBytes','RECORD_BYTES'],['outputBytes','OUTPUT_BYTES']])
    number(name, 'f64', field(field(input, 'limits'), key));
  const invalid = one(run, n => ts.isNewExpression(n) && n.expression.getText() === 'RangeError', 'invalid deadline error').arguments[0];
  requireValue(ts.isStringLiteral(invalid), 'deadline diagnostic');
  constants.push('pub(super) const INVALID_DEADLINES: &str = ' + JSON.stringify(invalid.text) + ';');
  const warning = call(wait, 'console.error').arguments[0];
  requireValue(ts.isStringLiteral(warning), 'shutdown warning');
  constants.push('pub(super) const SHUTDOWN_WARNING: &str =\n    ' + JSON.stringify(warning.text) + ';');
  constants.push('pub(crate) const JOURNAL_DIRECTORY: &str = ' + JSON.stringify(directory.arguments[1].text) + ';');
  return '// Generated from the desktop report job, worker, and main process.\n' + constants.join('\n') + '\n';
}
