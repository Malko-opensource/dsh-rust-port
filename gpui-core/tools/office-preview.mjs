import ts from 'typescript';

const sourceDirectory = 'packages/document/office-kit/src/';
export const officePreviewSources = ['index', 'queue', 'output', 'types'].map(name => sourceDirectory + name + '.ts');
export const officePreviewTarget = 'runtime/src/office_preview/contract.rs';

function requireShape(condition, detail) {
  if (!condition) throw new Error('Office preview source changed: ' + detail);
}

function stdSize(expression) {
  if (ts.isNumericLiteral(expression)) return Number(expression.text);
  if (ts.isBinaryExpression(expression) && expression.operatorToken.kind === ts.SyntaxKind.AsteriskToken) {
    return stdSize(expression.left) * stdSize(expression.right);
  }
  throw new Error('Unsupported Office size expression');
}

// Only the queue's bounded unsigned-integer and priority expressions cross this
// translation. New operands or operations must acquire an explicit Rust mapping.
function queuePolicy(tree) {
  const owner = tree.statements.find(node => ts.isClassDeclaration(node) && node.name.text === 'ConversionQueue');
  const method = name => owner.members.find(node => node.name?.text === name).body;
  function findDeclaration(node, name) {
    if (ts.isVariableDeclaration(node) && node.name.text === name) return node.initializer;
    return ts.forEachChild(node, child => findDeclaration(child, name));
  }
  const names = new Map(Object.entries({
    'job.request.source.bytes': 'size', 'this.config.maxInputBytes': 'input_limit',
    'this.config.maxReaders': 'reader_limit', 'this.sourceBytes': 'in_use',
    'this.reservation(job)': 'reserved', 'this.config.maxSourceBytes': 'limits.max_source_bytes',
    'this.background': 'background_running', 'this.config.maxBackgroundConversions': 'limits.max_background_conversions',
    'this.config.maxConcurrentConversions': 'limits.max_concurrent_conversions',
  }));
  function lower(node) {
    const raw = node.getText(tree);
    if (names.has(raw)) return names.get(raw);
    if (ts.isParenthesizedExpression(node)) return lower(node.expression);
    if (ts.isNumericLiteral(node) && Number.isSafeInteger(Number(node.text))) return Number(node.text) + 'u64';
    if (ts.isConditionalExpression(node))
      return 'if ' + lower(node.condition) + ' { ' + lower(node.whenTrue) + ' } else { ' + lower(node.whenFalse) + ' }';
    if (ts.isBinaryExpression(node)) {
      const op = node.operatorToken.getText(tree);
      if (op === '===' && ['request.priority', 'job.priority'].includes(node.left.getText(tree)) && ts.isStringLiteral(node.right)) {
        requireShape(['foreground', 'background'].includes(node.right.text), raw);
        return node.right.text === 'background' ? 'background' : '!background';
      }
      const left = lower(node.left), right = lower(node.right);
      if (op === '??') return left + '.unwrap_or(' + right + ')';
      if (['+', '-', '&&', '||', '<=', '<'].includes(op)) return '(' + left + ' ' + op + ' ' + right + ')';
    }
    if (ts.isCallExpression(node) && node.arguments.length === 2) {
      const operation = node.expression.getText(tree);
      if (operation === 'Math.min' || operation === 'Math.max') {
        return 'u64::' + operation.slice(5) + '(' + node.arguments.map(lower).join(', ') + ')';
      }
    }
    throw new Error('Unsupported Office queue expression: ' + raw);
  }
  const reservation = method('reservation').statements.find(ts.isReturnStatement).expression;
  const readerLimit = findDeclaration(method('readStored'), 'readerLimit');
  const eligible = findDeclaration(method('drain'), 'eligible');
  requireShape(ts.isArrowFunction(eligible), 'eligibility function');
  return ['pub fn reservation(size: Option<u64>, input_limit: u64) -> u64 { ' + lower(reservation) + ' }',
    '#[allow(unused_parens)]',
    'pub fn reader_capacity(reader_limit: u64, background: bool) -> u64 { ' + lower(readerLimit) + ' }',
    '#[allow(unused_parens)]',
    'pub fn eligible(in_use: u64, reserved: u64, background: bool, background_running: u64, limits: &super::Limits) -> bool { ' +
      lower(eligible.body) + ' }'];
}

export function officePreviewContract(sources) {
  const [host, queue, output, types] = officePreviewSources.map(path => {
    const tree = ts.createSourceFile(path, sources.get(path).toString(), ts.ScriptTarget.Latest, true);
    requireShape(!tree.parseDiagnostics.length, path);
    return tree;
  });
  const provider = host.statements.find(node => ts.isClassDeclaration(node) && node.name.text === 'OfficeKit');
  const body = name => provider.members.find(node => node.name?.text === name)?.body?.getText(host);
  const render = body('renderFile');
  const supported = [...render.matchAll(/extension !== '([a-z]+)'/g)].map(match => match[1]);
  const extensionType = types.statements.find(node => ts.isTypeAliasDeclaration(node) && node.name.text === 'OfficeExtension');
  const typeValues = extensionType.type.types.map(value => value.literal.text);
  requireShape(supported.length > 0 && supported.join('/') === typeValues.join('/'), 'render extensions');
  const reads = [...render.matchAll(/\b(files|fs)\.(readBytes|stat|resolve|processPath)\(/g)].map(match => match[1]+'.'+match[2]);
  requireShape(reads.join('/') === 'files.readBytes/files.stat/fs.resolve/fs.stat/fs.processPath/fs.readBytes/files.stat/files.stat' &&
    render.includes('current.absolutePath !== source.absolutePath || current.version !== source.version') &&
    render.includes('JSON.stringify([scope.sessionId, scope.workspaceRoot, source.absolutePath])') &&
    render.includes("cause.code === 'FS_TOO_LARGE'") && render.includes('assertUnchanged(authorized)'), 'file authority');
  const probe = /files\.readBytes\(scope, path, \{ range: \{ offset: (\d+), length: (\d+) \} \}/.exec(render);
  requireShape(probe && probe[1] === '0' && probe[2] === '1', 'authority probe');
  const failure = /new RemoteError\('document-render\/failed', '([^']+)', \{ reason: cause\.code \}/.exec(render);
  const cancel = /new RemoteError\('gateway\/cancelled', '([^']+)'/.exec(render);
  requireShape(failure && cancel && body('convert').includes("operation: { kind: 'pdf' }"), 'remote result');
  requireShape(queue.text.includes('JSON.stringify([request.source.key, request.source.version, request.extension, operation])') &&
    queue.text.includes("createHash('sha256').update(job.request.extension).update('\\0').update(job.operation).update('\\0')") &&
    queue.text.includes(".update(input.bytes).digest('hex')") && queue.text.includes('`${this.generation}:${digest}`'), 'content identity');
  const outputPath = /case 'pdf': \{\s*const outputPath = join\(directory, '([^']+)'\)/.exec(body('runEngine'));
  const scratch = /mkdtemp\(join\(tmpdir\(\), '([^']+)'\)\)/.exec(body('runOperation'));
  requireShape(scratch && outputPath && body('runOperation').includes('source.${request.extension}') &&
    body('runOperation').includes("flag: 'wx', mode: 0o600"), 'private conversion paths');
  const reasons = /switch \(code\) \{([\s\S]*?)throw new OfficeKitError\(code,/.exec(body('runOperation'));
  requireShape(reasons && body('runOperation').includes('cause instanceof TypeError || cause instanceof RangeError') &&
    body('runOperation').includes("throw new OfficeKitError('invalid-request', cause.message") &&
    body('runOperation').includes("default: throw new OfficeKitError('failed'"), 'Kit failure mapping');
  const engineCodes = [...reasons[1].matchAll(/case '([a-z-]+)':/g)].map(match => match[1]);
  const errorType = types.statements.find(node => ts.isTypeAliasDeclaration(node) && node.name.text === 'OfficeKitErrorCode');
  requireShape(engineCodes.length && engineCodes.every(code => errorType.type.types.some(node => node.literal.text === code)), 'Kit reason codes');
  const tail = /pdf\.subarray\(-(\d+)\)\.toString\('ascii'\)\.trimEnd\(\)\.endsWith\('([^']+)'\)/.exec(output.text);
  const png = /const PNG_SIGNATURE = Buffer\.from\(\[([^\]]+)\]\)/.exec(output.text);
  requireShape(tail && png && output.text.includes("pdf.subarray(0, 8).toString('ascii').match(/^%PDF-\\d\\.\\d/u)") &&
    output.text.includes('Buffer.alloc(info.size + 1)') && output.text.includes('constants.O_NOFOLLOW'), 'bounded output');
  const diagnostics = { readOutput: ['NONREGULAR','NONREGULAR','TOO_LARGE','TOO_LARGE','CHANGED'],
    readPdf: ['MALFORMED_PDF'], readPng: ['MALFORMED_PNG'] };
  const messages = new Map();
  for (const [name, names] of Object.entries(diagnostics)) {
    const routine = output.statements.find(node => ts.isFunctionDeclaration(node) && node.name.text === name);
    const errors = [...routine.body.getText(output).matchAll(/new OfficeKitError\('([^']+)', '([^']+)'\)/g)];
    requireShape(errors.length === names.length, name + ' failures');
    for (const [i, key] of names.entries()) {
      requireShape(errors[i][1] === (key === 'TOO_LARGE' ? 'output-too-large' : 'invalid-output') &&
        (!messages.has(key) || messages.get(key) === errors[i][2]), key);
      messages.set(key, errors[i][2]);
    }
  }
  const config = host.statements.flatMap(node => node.declarationList?.declarations ?? []).find(node => node.name.text === 'Config');
  const fields = config.initializer.arguments[0].properties;
  const defaults = ['maxConcurrentConversions', 'maxQueuedJobs', 'maxReaders', 'maxSourceBytes', 'maxBackgroundConversions',
    'maxCachedEntries', 'maxCachedBytes', 'maxSourceEntries', 'maxInputBytes', 'maxOutputBytes'].map(name => {
    const prop = fields.find(node => node.name?.text === name);
    requireShape(prop?.initializer?.expression?.name?.text === 'default', name);
    const value = stdSize(prop.initializer.arguments[0]);
    requireShape(Number.isSafeInteger(value) && value >= 0, name);
    return 'pub const ' + name.replace(/[A-Z]/g, c => '_' + c.toLowerCase()).toUpperCase() + ': u64 = ' + value + ';';
  });
  return ['// Generated from the pinned Office provider, conversion queue and output reader.', ...defaults,
    'pub const PROBE_OFFSET: u64 = ' + probe[1] + ';', 'pub const PROBE_LENGTH: usize = ' + probe[2] + ';',
    'pub const PDF_OPERATION: &str = r#"{\"kind\":\"pdf\"}"#;',
    'pub const SCRATCH_PREFIX: &str = ' + JSON.stringify(scratch[1]) + ';',
    'pub const PDF_FILENAME: &str = ' + JSON.stringify(outputPath[1]) + ';',
    'pub const PDF_TAIL: usize = ' + tail[1] + ';', 'pub const PDF_END: &[u8] = b' + JSON.stringify(tail[2]) + ';',
    'pub const PNG_SIGNATURE: &[u8] = &[' + png[1] + '];',
    'pub const FAILED: &str = ' + JSON.stringify(failure[1]) + ';',
    'pub const CANCELLED: &str = ' + JSON.stringify(cancel[1]) + ';', ...[...messages].map(([name, message]) => 'pub const ' + name + ': &str = ' + JSON.stringify(message) + ';'),
     'pub fn engine_reason(code: &str) -> super::Reason { match code {',
    ...engineCodes.map(code => '    ' + JSON.stringify(code) + ' => super::Reason::V_' + code.replaceAll('-', '_') + ','),
    '    _ => super::Reason::V_failed,', '} }', ...queuePolicy(queue), ''].join('\n');
}
