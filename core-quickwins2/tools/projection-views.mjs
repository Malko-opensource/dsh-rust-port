import ts from 'typescript';
import {schemaCompiler} from './native-json-schema-language.mjs';
import { rustString as quote } from './contracts.mjs';

export const projections = [
  ['packages/session/session-title/src/index.ts', 'titleProjectionDefinition', '@deepseek-ai/dsh-session-title'],
  ['packages/preset/agent-preset-registry/src/session.ts', 'agentPresetProjectionDefinition', '@deepseek-ai/dsh-agent-preset-registry'],
  ['packages/session-query/session-query/src/list-metadata.ts', 'sessionListMetadataDefinition', '@deepseek-ai/dsh-session-query-sqlite'],
  ['packages/core/agent/src/model-selection.ts', 'modelSelectionProjectionDefinition', '@deepseek-ai/dsh-agent-loop'],
];

function properties(node) {
  if (!ts.isObjectLiteralExpression(node)) throw Error('Expected projection object: ' + node.getText());
  const result = new Map();
  for (const item of node.properties) {
    if (!ts.isPropertyAssignment(item) || !ts.isIdentifier(item.name) || result.has(item.name.text)) {
      throw Error('Unknown projection property: ' + item.getText());
    }
    result.set(item.name.text, item.initializer);
  }
  return result;
}

function unwrap(node) {
  while (ts.isParenthesizedExpression(node) || ts.isSatisfiesExpression(node)) node = node.expression;
  return node;
}

function projection(path, raw, name, owner) {
  const source = ts.createSourceFile(path, raw.toString(), ts.ScriptTarget.Latest, true);
  if (source.parseDiagnostics.length) throw Error('Invalid TypeScript: ' + path);
  const locals = new Map(), compiler = schemaCompiler(source,{brandIdentity:true});
  for (const [decl,init] of compiler.locals) locals.set(decl.name.text,init);
  function schema(node) {
    const code=compiler.compile(node);
    if (!code) throw Error('Unsupported checkpoint schema at '+path+': '+node.getText(source));
    return code;
  }
  const spec = properties(unwrap(locals.get(name)));
  const wire = properties(spec.get('wire')), arrow = wire.get('view');
  if (!ts.isArrowFunction(arrow) || arrow.parameters.length !== 1 || !ts.isIdentifier(arrow.parameters[0].name)) throw Error('Invalid view');
  const param = arrow.parameters[0].name.text, body = unwrap(arrow.body);
  function member(n) {
    if (ts.isPropertyAccessExpression(n) && !n.questionDotToken && ts.isIdentifier(n.expression) && n.expression.text === param) {
      return quote(n.name.text);
    }
    throw Error('Unsupported checkpoint view operand: ' + n.getText());
  }
  let view;
  if (ts.isIdentifier(body) && body.text === param) view = 'View::Identity';
  else {
    const fields = [...properties(body)].map(([key, expr]) => {
      const coalesce = ts.isBinaryExpression(expr) && expr.operatorToken.kind === ts.SyntaxKind.QuestionQuestionToken;
      return '(' + [quote(key), member(coalesce ? expr.left : expr), coalesce ? 'Some(' + member(expr.right) + ')' : 'None'].join(', ') + ')';
    });
    view = 'View::Record(&[' + fields.join(', ') + '])';
  }
  const key = spec.get('key'), version = spec.get('stateVersion'), summary = wire.get('summary');
  if (!ts.isStringLiteral(key) || !ts.isNumericLiteral(version) || !/^\d+$/.test(version.text) ||
      (summary && ![ts.SyntaxKind.TrueKeyword, ts.SyntaxKind.FalseKeyword].includes(summary.kind))) throw Error('Invalid projection declaration');
  return 'Projection { key: ' + quote(key.text) + ', owner: ' + quote(owner) + ', version: ' + version.text +
    ', init: compiled::fold_' + key.text + '_init, apply: compiled::fold_' + key.text + '_apply, summary: ' + String(summary?.kind !== ts.SyntaxKind.FalseKeyword) + ', state: ' + schema(spec.get('stateSchema')) +
    ', view: ' + view + ', wire: ' + schema(wire.get('viewSchema')) + ' }';
}

export function projectionViews(sources) {
  const registrations = [
    projections[0][0], 'packages/preset/agent-preset-registry/src/index.ts',
    'packages/session-query/session-query/src/index.ts', 'packages/core/agent-loop/src/index.ts',
  ];
  for (const [i, [path, name]] of projections.entries()) {
    const owner = registrations[i];
    const tree = ts.createSourceFile(owner, sources.get(owner).toString(), ts.ScriptTarget.Latest, true);
    let count = 0;
    function visit(node) {
      if (ts.isCallExpression(node) && ts.isPropertyAccessExpression(node.expression) &&
          node.expression.name.text === 'register' && ts.isPropertyAccessExpression(node.expression.expression) &&
          node.expression.expression.name.text === 'sessionProjections' && node.arguments.length === 1 &&
          node.arguments[0].getText() === name) count++;
      ts.forEachChild(node, visit);
    }
    visit(tree);
    if (count !== 1) throw Error('Review registration owner for ' + path);
  }
  // The SQLite query service runs the abstract engine's registration even when search is disabled.
  const engine = sources.get('packages/session-query/session-query-sqlite/src/index.ts').toString();
  if (!engine.includes('class SqliteSessionQueryEngine extends SessionQueryEngine') ||
      !engine.includes('await super[Service.init]()')) throw Error('Review Session query registration');

  return '// Generated from the pinned Session projection definitions.\nuse super::{fold::compiled, Projection, Schema, View};\n' +
    'pub(super) static DEFINITIONS: &[Projection] = &[\n' +
    projections.map(([path, name, owner]) => '    ' + projection(path, sources.get(path), name, owner) + ',').join('\n') + '\n];\n';
}

export function cacheDomainContract(sources) {
  const path = 'packages/session/session-projection-cache/src/spec.ts';
  function initializer(path, name) {
    const tree = ts.createSourceFile(path, sources.get(path).toString(), ts.ScriptTarget.Latest, true);
    for (const stmt of tree.statements.filter(ts.isVariableStatement)) {
      const decl = stmt.declarationList.declarations.find(d => d.name.getText() === name);
      if (decl) return decl.initializer;
    }
    throw Error('Missing ' + name);
  }
  const define = initializer(path, 'projectionCacheDomainSpec');
  if (!ts.isCallExpression(define) || define.expression.getText() !== 'defineDomain' || define.arguments.length !== 1) throw Error('Invalid cache domain');
  const spec = properties(define.arguments[0]), domain = spec.get('name'), tables = properties(spec.get('tables'));
  if (spec.get('layout').text !== 'per-record' || !ts.isStringLiteral(domain) || tables.size !== 1) throw Error('Unsupported projection cache layout');
  const table = [...tables.keys()][0], versions = spec.get('compatibleVersions');
  if (![domain.text, table].every(name => /^[a-z][a-z0-9_]*$/.test(name)) || !ts.isArrayLiteralExpression(versions)) throw Error('Unknown cache table');
  const stamps = [spec.get('version'), ...versions.elements];
  const sqlite = initializer('packages/storage/storage-sqlite/src/schema.ts', 'STORAGE_SQLITE_SCHEMA_VERSION');
  if (![...stamps, sqlite].every(n => ts.isNumericLiteral(n) && /^\d+$/.test(n.text))) throw Error('Invalid storage version');
  return '// Generated from the pinned storage descriptors.\n' +
    'pub const DOMAIN: &str = ' + quote(domain.text) + ';\n' +
    'pub const TABLE: &str = ' + quote(table) + ';\n' +
    'pub const SELECT_RECORD: &str = ' + quote('SELECT value FROM "u_' + domain.text + '_' + table + '" WHERE key = ?1') + ';\n' +
    'pub const VERSIONS: &[u64] = &[' + stamps.map(n => n.text).join(', ') + '];\n' +
    'pub const SQLITE_FORMAT: i64 = ' + sqlite.text + ';\n';
}

