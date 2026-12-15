import ts from 'typescript';
import {pluginConfig} from './plugin-config.mjs';

const base = 'packages/client/connection/src/';
export const connectionHostSource = base + 'index.ts';
const bridge = base + 'http-bridge.ts';
const recoveryPath = base + 'recovery-config.ts';

function treeFor(path, sources) {
  const tree = ts.createSourceFile(path, sources.get(path).toString(), ts.ScriptTarget.Latest, true);
  if (tree.parseDiagnostics.length) throw Error('Invalid Connection configuration input ' + path);
  return tree;
}
function requireShape(condition) {
  if (!condition) throw Error('Unknown Connection configuration declaration');
}
function declaration(tree, name) {
  return tree.statements.filter(ts.isVariableStatement).filter(st =>
    (st.declarationList.flags & ts.NodeFlags.Const) && st.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword))
    .flatMap(st => [...st.declarationList.declarations]).find(d => d.name.text === name);
}
function numericProduct(node) {
  return ts.isNumericLiteral(node) || ts.isParenthesizedExpression(node) && numericProduct(node.expression)
    || ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.AsteriskToken
      && numericProduct(node.left) && numericProduct(node.right);
}

// The complete Host config must validate before its recovery field can be published.
// The browser receives this field only. trustedHosts and request limits stay on the Host.
export function connectionConfig(sources, schemas) {
  const host = treeFor(connectionHostSource, sources), owner = treeFor(bridge, sources);
  const constant = 'DEFAULT_MAX_REQUEST_BODY_BYTES';
  const imports = host.statements.find(st => ts.isImportDeclaration(st) &&
    st.moduleSpecifier.text === './http-bridge.ts')?.importClause?.namedBindings;
  requireShape(imports && ts.isNamedImports(imports));
  const local = imports.elements.find(item => (item.propertyName ?? item.name).text === constant)?.name.text;
  const bodyLimit = declaration(owner, constant)?.initializer;
  const hostConfig = declaration(host, 'Config')?.initializer;
  requireShape(local && bodyLimit && numericProduct(bodyLimit) && hostConfig);
  let limitSite, stringSite;
  function visit(node) {
    if (ts.isIdentifier(node) && node.text === local) {
      requireShape(!limitSite && ts.isCallExpression(node.parent) && node.parent.arguments.length === 1 &&
        node.parent.expression.name?.text === 'default');
      limitSite = node;
    }
    if (ts.isIdentifier(node) && node.text === 'String') {
      const call = node.parent;
      requireShape(!stringSite && ts.isCallExpression(call) && call.arguments.length === 1 &&
        call.arguments[0] === node && ts.isPropertyAccessExpression(call.expression) && call.expression.name.text === 'array' &&
        ts.isIdentifier(call.expression.expression));
      stringSite = node;
    }
    ts.forEachChild(node, visit);
  }
  visit(hostConfig);
  requireShape(limitSite && stringSite);
  const recovery = schemas.get(recoveryPath)?.find(item => item.owner === 'ConnectionRecoveryConfigSchema' && item.shareable);
  requireShape(recovery);
  // Schema.from(String) constructs a required string in the pinned Schemastery source.
  const edits = [[limitSite, '(' + bodyLimit.getText(owner) + ')'],
    [stringSite, stringSite.parent.expression.expression.text + '.string().required()']];
  let edited = host.text;
  for (const [site, value] of edits.sort(([a],[b]) => b.pos - a.pos))
    edited = edited.slice(0, site.getStart(host)) + value + edited.slice(site.end);
  const lookup = (spec, name) => spec === './recovery-config.ts' && name === recovery.owner ? recovery : undefined;
  const [config] = pluginConfig(connectionHostSource, edited, lookup, true) ?? [];
  requireShape(config?.owner === 'Config' && config.schema.fields.recovery?.volatile &&
    !config.schema.fields.trustedHosts?.volatile && !config.schema.fields.maxRequestBodyBytes?.volatile);
  return {...config, importedValues: {source: bridge, names: [[local, constant]]}};
}
