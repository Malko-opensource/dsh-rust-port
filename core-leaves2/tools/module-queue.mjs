import ts from 'typescript';

export const moduleRegistryPath = 'packages/client/modules/src/index.ts';
export function graphContract(raw) {
  const tree = ts.createSourceFile(moduleRegistryPath,raw.toString(),ts.ScriptTarget.Latest,true);
  const constants = new Map(tree.statements.filter(ts.isVariableStatement).flatMap(stmt =>
    stmt.declarationList.declarations.map(d=>[d.name.getText(tree),d.initializer])));
  const literal = name => {
    const value = constants.get(name);
    if (!value || !ts.isStringLiteral(value)) throw Error('Missing graph constant '+name);
    return value.text;
  };
  const width = constants.get('HASH_REVISION_LENGTH');
  const limit = constants.get('MAX_COMBO_URL_BYTES');
  if (!width || !ts.isNumericLiteral(width) || +width.text <= 0 || +width.text > 40 ||
      !limit || !ts.isBinaryExpression(limit) || limit.operatorToken.kind !== ts.SyntaxKind.AsteriskToken ||
      !ts.isNumericLiteral(limit.left) || !ts.isNumericLiteral(limit.right) ||
      constants.get('PARSER_PRELOAD_IDS')?.getText(tree) !== '[CLIENT_MODULES_ID] as const')
    throw Error('Unsupported module graph protocol constants');
  const prefix = literal('PLUGIN_ROUTE');
  if (!/^\/[a-zA-Z0-9_-]+$/.test(prefix)) throw Error('Unsupported plugin route');
  const length = Number(width.text);
  return [
    '// Generated from the host module graph protocol.',
    'const BOOTSTRAP: &str = '+JSON.stringify(literal('CLIENT_MODULES_ID'))+';',
    'const PREFIX: &str = '+JSON.stringify(prefix.slice(1))+';',
    'const LIMIT: usize = '+(Number(limit.left.text)*Number(limit.right.text))+';',
    'const WIDTH: usize = '+length+';',
    'const PLACEHOLDER: &str = '+JSON.stringify('0'.repeat(length))+';',
    '',
  ].join('\n');
}

function queueParts(raw) {
  const tree = ts.createSourceFile(moduleRegistryPath,raw.toString(),ts.ScriptTarget.Latest,true);
  const declaration = (nodes,name) => nodes.flatMap(n => ts.isVariableStatement(n) ? [...n.declarationList.declarations] : [])
    .find(d => d.name.getText(tree) === name)?.initializer;
  const id = declaration(tree.statements,'CLIENT_MODULES_ID');
  const fn = tree.statements.find(n=>ts.isFunctionDeclaration(n) && n.name?.text === 'bootInjections');
  if (!id || !ts.isStringLiteral(id) || !fn?.body) throw Error('Missing module bootstrap');
  const encoded = declaration(fn.body.statements,'bootstrapId');
  const tpl = declaration(fn.body.statements,'queue');
  if (encoded?.getText(tree) !== 'JSON.stringify(CLIENT_MODULES_ID)' || !tpl || !ts.isTemplateExpression(tpl))
    throw Error('Unreviewed module registration queue');
  let code = tpl.head.text;
  for (const span of tpl.templateSpans) {
    const name = span.expression.getText(tree);
    if (name !== 'bootstrapId' && name !== 'CLIENT_MODULES_ID') throw Error('Unreviewed bootstrap interpolation ' + name);
    code += (name === 'bootstrapId' ? JSON.stringify(id.text) : id.text) + span.literal.text;
  }
  const script = ts.createSourceFile('module-queue.js',code,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  if (script.parseDiagnostics.length || !/window\.__ModuleLoader__\s*=/.test(code)) throw Error('Invalid module bootstrap script');
  return {id:id.text, code};
}

export function queueSource(raw) {
  return queueParts(raw).code;
}

export function moduleQueue(raw, revision) {
  const {id, code} = queueParts(raw);
  return ['// Generated from the pinned HTML bootstrap queue.', 'export const modulesId = '+JSON.stringify(id)+';',
    'export const revision = '+JSON.stringify(revision)+';', 'export const queueText = '+JSON.stringify(code)+';', 'export function installModuleQueue(window) {',code,
    'return window.__ModuleLoader__;', '}', ''].join('\n');
}
