import ts from 'typescript';
import {scalarRegex,rustPattern} from './scalar-regex.mjs';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const { t, safeRe, src } = require('semver/internal/re');
const { MAX_LENGTH, MAX_SAFE_INTEGER } = require('semver/internal/constants');
const requiredFiles = ['profile-compatibility', 'bundle-platform', 'plugin-compatibility'];

function initializer(tree, name) {
  for (const stmt of tree.statements.filter(ts.isVariableStatement)) {
    const decl = stmt.declarationList.declarations.find(d => d.name.getText(tree) === name);
    if (decl?.initializer) return decl.initializer;
  }
  throw Error('missing profile metadata declaration ' + name);
}

// Compile the diagnostic's string expressions. Unknown syntax stops the port.
function diagnostic(tree) {
  const fn = tree.statements.find(s => ts.isFunctionDeclaration(s) && s.name?.text === 'pluginCompatibilityWarning');
  if (!fn?.body || fn.parameters.length !== 1) throw Error('missing compatibility diagnostic');
  const receiver = fn.parameters[0].name.getText(tree);
  const locals = new Set();
  const literal = text => JSON.stringify(text).replaceAll('\\u0000','\\0');
  function expression(node) {
    if (ts.isParenthesizedExpression(node)) return expression(node.expression);
    if (ts.isStringLiteralLike(node)) return literal(node.text);
    if (ts.isIdentifier(node) && locals.has(node.text)) return node.text;
    if (ts.isPropertyAccessExpression(node) && node.expression.getText(tree) === receiver) {
      const field = {name:'name',version:'version',runtimeVersion:'runtime_version',requirements:'requirements',exempted:'exempted'}[node.name.text];
      if (field) return 'issue.' + field;
    }
    if (ts.isCallExpression(node) && node.expression.getText(tree) === 'JSON.stringify' && node.arguments.length === 1) {
      return 'serde_json::to_string(&' + expression(node.arguments[0]) + ').expect("JSON compatibility field")';
    }
    if (ts.isConditionalExpression(node)) {
      return 'if ' + expression(node.condition) + ' { ' + expression(node.whenTrue) + ' } else { ' + expression(node.whenFalse) + ' }';
    }
    const parts = [];
    function part(n) {
      if (ts.isBinaryExpression(n) && n.operatorToken.kind === ts.SyntaxKind.PlusToken) { part(n.left); part(n.right); }
      else if (ts.isTemplateExpression(n)) {
        parts.push([n.head.text]);
        for (const span of n.templateSpans) parts.push([null,expression(span.expression)],[span.literal.text]);
      } else if (ts.isStringLiteralLike(n)) parts.push([n.text]);
      else parts.push([null,expression(n)]);
    }
    if (!ts.isTemplateExpression(node) && !(ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.PlusToken)) {
      throw Error('unsupported diagnostic expression ' + node.getText(tree));
    }
    part(node);
    const fmt = parts.map(([text]) => text === null ? '{}' : text.replaceAll('{','{{').replaceAll('}','}}')).join('');
    return 'format!(' + [literal(fmt),...parts.filter(p => p[0] === null).map(p => p[1])].join(', ') + ')';
  }
  const body = [];
  for (const stmt of fn.body.statements) {
    if (ts.isVariableStatement(stmt) && (stmt.declarationList.flags & ts.NodeFlags.Const) && stmt.declarationList.declarations.length === 1) {
      const decl = stmt.declarationList.declarations[0];
      if (!ts.isIdentifier(decl.name) || !/^[a-z][a-z_0-9]*$/.test(decl.name.text) || !decl.initializer) throw Error('invalid diagnostic binding');
      body.push('    let ' + decl.name.text + ' = ' + expression(decl.initializer) + ';'); locals.add(decl.name.text);
    } else if (ts.isReturnStatement(stmt) && stmt.expression && stmt === fn.body.statements.at(-1)) {
      body.push('    ' + expression(stmt.expression));
    } else throw Error('unsupported diagnostic statement');
  }
  return ['pub(super) fn compatibility_warning(issue: &super::profile_compatibility::Issue) -> String {',...body,'}'].join('\n');
}

export function profileContracts(sources, dependency, upstreamLock) {
  const pkg = require('semver/package.json');
  if (pkg.version !== dependency?.version || !dependency.integrity ||
      !upstreamLock.includes('\n  semver@' + pkg.version + ':\n    resolution: {integrity: ' + dependency.integrity + '}')) {
    throw Error('expected the exact upstream semver dependency');
  }
  const [permission, admission, compatibility] = requiredFiles.map(name => {
    const path = 'packages/boot/app-boot/src/' + name + '.ts';
    return ts.createSourceFile(path, sources.get(path).toString(), ts.ScriptTarget.Latest, true);
  });
  const file = initializer(permission, 'PROFILE_COMPATIBILITY_FILENAME');
  const key = initializer(permission, 'PACKAGE_NAME');
  const freeze = initializer(admission, 'NODE_PLATFORMS');
  if (!ts.isStringLiteral(file) || !ts.isRegularExpressionLiteral(key) || !key.text.endsWith('/') ||
      !ts.isCallExpression(freeze) || freeze.expression.getText(admission) !== 'Object.freeze' || freeze.arguments.length !== 1) {
    throw Error('unsupported profile admission declarations');
  }
  const array = freeze.arguments[0];
  if (!ts.isSatisfiesExpression(array) || !ts.isArrayLiteralExpression(array.expression) ||
      !array.expression.elements.every(ts.isStringLiteral)) throw Error('expected literal host platforms');
  const regex = (id, pattern) => {
    // All whitespace in comparator expressions has already been normalized to ASCII space.
    const ascii = pattern.replaceAll('\\d','[0-9]').replaceAll('\\s',' ').replaceAll('\\/','/');
    if (ascii.includes('"#')) throw Error('unexpected regex literal delimiter');
    return 'pub(super) static ' + id + ': LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"' + ascii + '"#).expect("generated ' + id + '"));';
  };
  const tokens = ['FULL','COMPARATOR','XRANGE','CARET','TILDE','HYPHENRANGE','COMPARATORTRIM','TILDETRIM','CARETTRIM','STAR','GTE0PRE','BUILD'];
  return ['// Generated from pinned profile metadata and npm semver ' + pkg.version + '.',
    ...readFileSync(require.resolve('semver/LICENSE'),'utf8').trimEnd().split('\n').map(line => '//' + (line.trimEnd() ? ' ' + line.trimEnd() : '')),
    'use regex::Regex;', 'use std::sync::LazyLock;',
    'pub(super) const EXEMPTIONS_FILE: &str = ' + JSON.stringify(file.text) + ';',
    'pub(super) const NODE_PLATFORMS: &[&str] = &[' + array.expression.elements.map(e => JSON.stringify(e.text)).join(', ') + '];',
    'pub(super) const MAX_LENGTH: usize = ' + MAX_LENGTH + ';',
    'pub(super) const MAX_SAFE: u64 = ' + MAX_SAFE_INTEGER + ';',
    'pub(super) static PACKAGE_NAME: LazyLock<crate::scalar_pattern::Pattern> = LazyLock::new(|| '+rustPattern(scalarRegex(key.text))+');',
    regex('BUILD_STRIP',src[t.BUILD]),
    ...tokens.map(id => regex(id,safeRe[t[id]].source)), diagnostic(compatibility), ''].join('\n');
}
