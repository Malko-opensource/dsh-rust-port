import ts from 'typescript';

export const workspaceFilesSources = ['packages/api/workspace-files/src/index.ts', 'packages/fs/fs-local/src/fsio.ts'];
export const workspaceFilesTarget = 'runtime/src/workspace_files/contract.rs';

function requireSource(ok, label) {
  if (!ok) throw Error('Unrecognized workspace file contract: ' + label);
}

function readTree(path, sources) {
  const bytes = sources.get(path);
  requireSource(bytes !== undefined, path);
  const tree = ts.createSourceFile(path, bytes.toString(), ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  requireSource(tree.parseDiagnostics.length === 0, path);
  return tree;
}

function literal(text) {
  // JSON and Rust source escapes agree for the printable error texts in this importer.
  requireSource(!/[\x00-\x1f]/u.test(text), 'control character in literal');
  return JSON.stringify(text);
}

function pieces(node) {
  if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) return [{text:node.text}];
  requireSource(ts.isTemplateExpression(node), 'expected a message template');
  return [{text:node.head.text}, ...node.templateSpans.flatMap(span => [
    {expression:span.expression.getText()}, {text:span.literal.text},
  ])];
}

function sites(owner, code, count) {
  const messages = [];
  function visit(node) {
    if (ts.isNewExpression(node) && node.expression.getText() === 'RemoteError' && node.arguments?.[0]?.text === code) {
      messages.push(pieces(node.arguments[1]));
    }
    ts.forEachChild(node, visit);
  }
  requireSource(owner, code);
  visit(owner);
  requireSource(messages.length === count, owner.name.text + ' ' + code);
  return messages;
}

function message(name, sequence, operands) {
  const used = new Set(), body = [];
  for (const part of sequence) {
    if (part.expression !== undefined) {
      const operand = operands[part.expression];
      requireSource(operand, name + ': ' + part.expression);
      const [arg, type] = operand;
      used.add(operand);
      body.push(type === '&WireText' ? 'units.extend_from_slice(&' + arg + '.0);' :
        'units.extend(' + arg + (type === '&str' ? '' : '.to_string()') + '.encode_utf16());');
    } else if (part.text) {
      body.push('units.extend(' + literal(part.text) + '.encode_utf16());');
    }
  }
  const declared = [...new Map(Object.values(operands).map(o => [o[0], o])).values()];
  requireSource(new Set([...used].map(o => o[0])).size === declared.length, name + ' operands');
  return ['pub(super) fn ' + name + '(' + declared.map(([arg,type]) => arg + ': ' + type).join(', ') + ') -> WireText {',
    '    let mut units = Vec::new();', ...body.map(line => '    ' + line), '    WireText(units)', '}'].join('\n');
}

function versionFunction(file) {
  const fn = file.statements.find(s => ts.isFunctionDeclaration(s) && s.name?.text === 'versionOf');
  const expression = fn?.body?.statements[0]?.expression;
  requireSource(fn?.body?.statements.length === 1 && ts.isCallExpression(expression) &&
    expression.expression.getText() === 'brandString' && expression.arguments.length === 1, 'native file version');
  const sequence = pieces(expression.arguments[0]);
  const fields = {'info.dev':'device', 'info.ino':'inode', 'info.size':'size', 'info.mtimeNs':'modified', 'info.ctimeNs':'changed'};
  const used = new Set();
  const format = sequence.map(part => {
    if (part.expression !== undefined) {
      requireSource(Object.hasOwn(fields, part.expression), 'native version field ' + part.expression);
      used.add(part.expression);
      return '{' + fields[part.expression] + '}';
    }
    return part.text.replaceAll('{', '{{').replaceAll('}', '}}');
  }).join('');
  requireSource(used.size === Object.keys(fields).length, 'native version fields');
  return ['pub(crate) fn version(', '    device: u64,', '    inode: u64,', '    size: u64,', '    modified: i128,', '    changed: i128,', ') -> WireText {',
    '    WireText::from(format!(' + literal(format) + ').as_str())', '}'].join('\n');
}

function textContract(api, fs, method, path) {
  const fn = (tree, name) => tree.statements.find(n => ts.isFunctionDeclaration(n) && n.name?.text === name);
  const cut = fn(api, 'cutPage');
  const stream = fn(fs, 'streamWholeText');
  function property(node, name) {
    if (ts.isPropertyAssignment(node) && node.name.getText() === name) return node.initializer;
    return ts.forEachChild(node, n => property(n, name));
  }
  const config = property(api, 'maxLines');
  requireSource(config && ts.isCallExpression(config) && config.expression.getText() === 'z.number().step(1).min(1).default', 'maxLines default');
  const sample = fs.statements.filter(ts.isVariableStatement).flatMap(s => [...s.declarationList.declarations])
    .find(d => d.name.getText() === 'BINARY_SAMPLE_BYTES')?.initializer;
  const constants = [[config.arguments[0], 'DEFAULT_MAX_LINES', 'f64'], [sample, 'BINARY_SAMPLE_BYTES', 'usize']];
  const output = constants.map(([value, name, type]) => {
    requireSource(value && ts.isNumericLiteral(value) && Number.isSafeInteger(Number(value.text)) && Number(value.text) > 0, name);
    return 'pub(super) const ' + name + ': ' + type + ' = ' + Number(value.text) + (type === 'f64' ? '.0' : '') + ';';
  });
  function guard(owner, fragments) {
    const body = owner?.body?.getText().replace(/\s+/gu, ' ');
    for (const fragment of fragments) requireSource(body?.includes(fragment), 'text page ' + fragment);
  }
  function calls(root, callee) {
    const matches = [];
    function visit(node) {
      if (ts.isCallExpression(node) && node.expression.getText() === callee) matches.push(node);
      ts.forEachChild(node, visit);
    }
    visit(root);
    return matches;
  }
  const separators = calls(cut, 'chunk.indexOf');
  const joins = calls(cut, 'lines.join');
  requireSource(separators.length === 1 && separators[0].arguments[1]?.getText() === 'position' &&
    joins.length === 2 && joins[0].arguments[0].text === joins[1].arguments[0].text, 'page delimiters');
  function delimiter(call, name) {
    const value = call.arguments[0];
    requireSource(ts.isStringLiteral(value) && /^[\t\r\n\x20-\x7e]$/u.test(value.text), name);
    return 'pub(super) const ' + name + ': &str = ' + JSON.stringify(value.text) + ';';
  }
  output.push(delimiter(separators[0], 'PAGE_SEPARATOR'), delimiter(joins[0], 'PAGE_JOIN'));
  guard(cut, ['offset + limit - 1', 'bytes += size', 'bytes > maxBytes', 'if (lines.length > 0) admit(1)',
    "admit(Buffer.byteLength(segment, 'utf8'))", 'const segment = newline === -1 ? chunk.slice(position) : chunk.slice(position, newline)',
    'if (lineNumber > last)', 'if (lineNumber >= offset) complete()', 'lineNumber += 1', 'position = newline + 1',
    'if (current.length > 0) complete()']);
  guard(stream, ["new TextDecoder('utf-8', { fatal: true })", 'BINARY_SAMPLE_BYTES - sampledBytes', 'sample.includes(0)',
    'sampledBytes += sample.length', 'scanBinarySample(chunk) yield decodeUtf8Stream(decoder, chunk', 'yield decodeUtf8Stream(decoder, undefined']);
  guard(fn(fs, 'decodeUtf8Stream'), ['decoder.decode(chunk, { stream: true }) : decoder.decode()', 'throw notTextError(verb, displayPath)']);
  guard(method('resolvePage'), ["? 1 : integerAtLeast(range.offset, 1, 'offset')", "? this.config.maxLines : integerAtLeast(range.limit, 1, 'limit')", 'limit > this.config.maxLines']);
  guard(method('read'), ['page.text.includes(NUL)', 'offset, text: page.text, lines: page.lines, eof: page.eof']);
  return [...output,
    message('page_cap', sites(cut, 'workspace-file/too-large', 1)[0], {offset:['offset','u64'],last:['last','&str'],path,maxBytes:['max_bytes','u64']}),
    message('page_limit', sites(method('resolvePage'), 'gateway/bad-request', 1)[0], {'this.config.maxLines':['max_lines','&str']}),
    message('page_nul', sites(method('read'), 'workspace-file/not-text', 1)[0], {path}),
    message('page_encoding', sites(method('cutPage'), 'workspace-file/not-text', 1)[0], {path}),
  ];
}

export function workspaceFilesContract(sources) {
  const [api, fs] = workspaceFilesSources.map(path => readTree(path, sources));
  const service = api.statements.find(s => ts.isClassDeclaration(s) && s.name?.text === 'WorkspaceFiles');
  requireSource(service, 'WorkspaceFiles');
  const method = name => service.members.find(m => ts.isMethodDeclaration(m) && m.name.text === name);
  const messages = ['// Generated from the pinned workspace-files Remote errors and fs-local version template.',
    'use crate::wire::WireText;', versionFunction(fs)];
  for (const [methodName, name] of [['inspect','PATH_REQUIRED'], ['relativePath','RELATIVE_REQUIRED'], ['resolveWindow','UNSAFE_END']]) {
    const [parts] = sites(method(methodName), 'gateway/bad-request', 1);
    requireSource(parts.length === 1 && typeof parts[0].text === 'string', methodName + ' literal');
    messages.push('pub(super) const ' + name + ': &str = ' + literal(parts[0].text) + ';');
  }
  const path = ['path', '&WireText'], kind = ['kind', '&str'], limit = ['limit', 'u64'];
  const notFound = ['inspect', 'locateFile'].map(name =>
    message('missing', sites(method(name), 'workspace-file/not-found', 1)[0], {path}));
  requireSource(notFound[0] === notFound[1], 'missing file diagnostics');
  const notRegular = sites(method('locateFile'), 'workspace-file/not-regular-file', 2).map(parts =>
    message('not_regular', parts, {path, 'entry.type':kind, 'info.type':kind}));
  requireSource(notRegular[0] === notRegular[1], 'file-kind diagnostics');
  const integer = api.statements.find(s => ts.isFunctionDeclaration(s) && s.name?.text === 'integerAtLeast');
  messages.push(...textContract(api, fs, method, path), notFound[0], notRegular[0],
    message('range_cap', sites(method('resolveWindow'), 'workspace-file/too-large', 1)[0],
      {length:['length','u64'], path, 'this.config.maxBytes':limit}),
    message('file_cap', sites(method('readBytes'), 'workspace-file/too-large', 1)[0], {path, limit}),
    message('minimum', sites(integer, 'gateway/bad-request', 1)[0], {name:['name','&str'], min:['min','u64']}));
  return messages.join('\n\n') + '\n';
}
