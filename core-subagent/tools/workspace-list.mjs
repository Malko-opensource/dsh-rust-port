import ts from 'typescript';

export const workspaceListSources = [
  'packages/api/workspace-files/src/index.ts',
  'packages/api/workspace-files/src/types.ts',
  'packages/fs/fs-local/src/fsio.ts',
  'packages/api/workspace-files/tests/list.spec.ts',
];
export const workspaceListTarget = 'runtime/src/workspace_files/list_contract.rs';

function check(value, label) {
  if (!value) throw Error('Unrecognized workspace listing contract: ' + label);
  return value;
}

function all(owner, predicate) {
  const matches = [];
  function visit(node) {
    if (predicate(node)) matches.push(node);
    ts.forEachChild(node, visit);
  }
  visit(owner);
  return matches;
}

function shape(owner, fragments) {
  const text = owner.getText().replace(/\s+/g, ' ');
  for (const fragment of fragments) check(text.includes(fragment), fragment);
}

function pathError(owner, code) {
  const constructors = all(owner, node => ts.isNewExpression(node) &&
    node.expression.getText() === 'RemoteError' && node.arguments?.[0].text === code);
  const template = constructors.map(node => node.arguments[1]).find(node =>
    ts.isTemplateExpression(node) && node.templateSpans.length === 1);
  check(template && template.templateSpans[0].expression.getText() === 'path', code);
  return [template.head.text, template.templateSpans[0].literal.text];
}

function fixtureEntries(owner, firstName) {
  const array = all(owner, node => ts.isArrayLiteralExpression(node) && node.elements.length &&
    node.elements.every(ts.isObjectLiteralExpression) &&
    node.elements[0].properties[0]?.initializer?.text === firstName);
  check(array.length === 1, 'listing fixture ' + firstName);
  return array[0].elements.map(node => {
    const fields = Object.fromEntries(node.properties.map(p => [p.name.getText(), p.initializer]));
    check(ts.isStringLiteral(fields.name) && ts.isStringLiteral(fields.type), 'fixture entry');
    const size = fields.size ? 'Some(' + check(ts.isNumericLiteral(fields.size) && fields.size.text, 'fixture size') + ')' : 'None';
    return '    (' + JSON.stringify(fields.name.text) + ', ' + JSON.stringify(fields.type.text) + ', ' + size + '),';
  }).join('\n');
}

export function workspaceListContract(sources) {
  const [api, types, fs, tests] = workspaceListSources.map(p => {
    const tree = ts.createSourceFile(p, check(sources.get(p), p).toString(), ts.ScriptTarget.Latest, true);
    check(tree.parseDiagnostics.length === 0, p);
    return tree;
  });
  const service = api.statements.find(n => ts.isClassDeclaration(n) && n.name.text === 'WorkspaceFiles');
  const method = name => check(service.members.find(m => ts.isMethodDeclaration(m) && m.name.text === name), name);
  const fn = (tree, name) => check(tree.statements.find(n => ts.isFunctionDeclaration(n) && n.name?.text === name), name);
  shape(method('list'), ["entry.type !== 'directory' && entry.type !== 'symlink'", "if (entry.type === 'symlink')",
    "info?.type !== 'directory'", 'children.slice(0, this.config.maxEntries).map(directoryEntry)', 'children.length > this.config.maxEntries']);
  shape(method('inspect'), ['path.length === 0', 'this.ctx.fs.resolve(workspaceRoot, { signal })',
    'this.ctx.fs.lstat(path, { cwd: workspaceRoot }, signal)', 'if (entry === undefined)']);
  // The existing regular-file contract emits this template. Both API gates must still agree.
  const wrongKind = owner => all(owner, n => ts.isTemplateExpression(n) && n.templateSpans.length === 2 &&
    n.templateSpans[0].expression.getText() === 'path' && n.templateSpans[1].expression.getText() === 'entry.type')
    .map(n => [n.head.text, ...n.templateSpans.map(span => span.literal.text)]);
  const [fileMessage] = wrongKind(method('locateFile'));
  const [listMessage] = wrongKind(method('list'));
  check(fileMessage && listMessage && JSON.stringify(fileMessage) === JSON.stringify(listMessage), 'file and directory kind diagnostic');
  shape(method('confine'), ['this.ctx.fs.contains(root, target)', 'workspacePathOf(this.ctx.fs.fileUrl(root), this.ctx.fs.fileUrl(target))',
    'workspaceDescent(root.displayPath, target.displayPath)']);
  shape(fn(api, 'workspacePathOf'), ["target.slice(root.length + 1).split('/').map(decodeURIComponent).join('/')"]);
  shape(fn(api, 'directoryEntry'), ['name: child.name', 'type: child.type', 'child.size === undefined ? {} : { size: child.size }']);
  shape(fn(fs, 'listDirectory'), ['entries.sort((left, right) => left.name.localeCompare(right.name))',
    'resolveListedChildTarget(target, entry.name)', 'probe(childTarget.targetKey)', "type: childInfo?.type ?? 'other'",
    "childInfo?.type === 'file' ? { size: childInfo.size }", "throwIfAborted(signal, 'list')"]);
  const entry = types.statements.find(n => ts.isInterfaceDeclaration(n) && n.name.text === 'WorkspaceDirectoryEntry');
  check(entry.members.map(m => m.name.text).join(',') === 'name,type,size' && entry.members[2].questionToken, 'entry fields');
  shape(entry.members[1], ["'file' | 'directory' | 'other'"]);
  const cfg = service.members.find(m => m.name?.text === 'Config').initializer.arguments[0].properties.find(p => p.name.text === 'maxEntries').initializer;
  check(ts.isCallExpression(cfg) && cfg.expression.getText() === 'z.number().step(1).min(1).default', 'maxEntries schema');
  const cap = cfg.arguments[0];
  check(ts.isNumericLiteral(cap) && Number.isSafeInteger(Number(cap.text)) && Number(cap.text) > 0, 'default maxEntries');
  const parts = ['// Generated from the workspace listing, fs-local and original list fixtures.',
    'use crate::wire::WireText;', 'pub(super) const DEFAULT_MAX_ENTRIES: f64 = ' + cap.text + '.0;'];
  for (const [name, owner, code] of [['outside', 'confine', 'workspace-file/outside-workspace'], ['link_not_directory', 'list', 'workspace-file/not-directory']]) {
    const [prefix,suffix] = pathError(method(owner), code);
    parts.push('pub(super) fn ' + name + '(path: &WireText) -> WireText {\n    let mut units: Vec<u16> = ' + JSON.stringify(prefix) +
      '.encode_utf16().collect();\n    units.extend_from_slice(&path.0);\n    units.extend(' + JSON.stringify(suffix) + '.encode_utf16());\n    WireText(units)\n}');
  }
  for (const [key, first] of [['ROOT_ENTRIES','.hidden'],['LINK_ENTRIES','dangling']]) {
    parts.push('#[cfg(test)]\n#[rustfmt::skip]\npub(super) const ' + key + ': &[(&str, &str, Option<u64>)] = &[\n' +
      fixtureEntries(tests, first) + '\n];');
  }
  return parts.join('\n\n') + '\n';
}
