import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const editorPath = 'packages/boot/config-editor/src/index.ts';
export const contextPath = 'packages/boot/app-boot/src/profile-context.ts';

function required(value, label) {
  if (!value) throw Error('Unmapped profile editor source: ' + label);
  return value;
}

function first(node, predicate) {
  if (predicate(node)) return node;
  return ts.forEachChild(node, child => first(child, predicate));
}

function parse(inputs, path) {
  const bytes = required(inputs.get(path), path);
  const tree = ts.createSourceFile(path, bytes.toString(), ts.ScriptTarget.Latest, true);
  required(tree.parseDiagnostics.length === 0, path);
  return tree;
}

function diagnostics(method) {
  const messages = [];
  function visit(node) {
    if (ts.isThrowStatement(node) && ts.isNewExpression(node.expression) && node.expression.expression.text === 'Error') {
      messages.push(node.expression.arguments[0]);
    }
    ts.forEachChild(node, visit);
  }
  visit(method);
  return messages;
}

function layerNames(reader) {
  const spreads = required(first(reader, node => ts.isArrayLiteralExpression(node)
    && node.elements.length === 4 && node.elements.every(ts.isSpreadElement)), 'layer ordering');
  const names = spreads.elements.map(item => {
    const expr = item.expression.getText();
    if (expr.startsWith('readBundlePatches(')) return 'Bundle';
    if (expr.includes('context.patchPath')) return 'Profile';
    if (expr.includes('join(context.home, PROFILE_PATCH_FILENAME)')) return 'Home';
    if (expr.includes('context.overlayPaths.flatMap(')) return 'Overlays';
    throw Error('Unexpected profile layer ' + expr);
  });
  required(new Set(names).size === 4, 'distinct layers');
  return names;
}

export function profileEditorContract(inputs) {
  const tree = parse(inputs, editorPath);
  const context = parse(inputs, contextPath);
  const owner = required(tree.statements.find(node => ts.isClassDeclaration(node) && node.name?.text === 'ConfigEditor'), 'editor');
  const member = name => required(owner.members.find(node => node.name?.text === name), name);
  const lines = ['// Generated from the pinned profile editor and composition reader.'];
  const constant = (key, value) => lines.push('pub(super) const '+key+': &str = '+rustString(value)+';');
  const methods = {
    synchronize:['UNAVAILABLE','CHANGED_DURING_RELOAD'], replaceConfig:['UNAVAILABLE','INACTIVE'],
    commit:['NOT_A_SEQUENCE','overridden'], insert:['duplicate'], remove:['not_inserted']
  };
  const constants = new Map();
  for (const [name, keys] of Object.entries(methods)) {
    const messages = diagnostics(member(name));
    required(messages.length === keys.length, name + ' error count');
    for (const [i, key] of keys.entries()) {
      const message = messages[i];
      if (key === key.toUpperCase()) {
        required(ts.isStringLiteral(message), key);
        if (constants.has(key)) required(constants.get(key) === message.text, key);
        else constant(key, message.text);
        constants.set(key, message.text);
      } else {
        required(ts.isTemplateExpression(message) && message.templateSpans.length === 1, key);
        const span = message.templateSpans[0];
        required(['id','row.id'].includes(span.expression.getText()), key + ' argument');
        const formatText = value => value.replaceAll('{','{{').replaceAll('}','}}');
        const format = rustString(formatText(message.head.text) + '{}' + formatText(span.literal.text));
        lines.push('pub(super) fn '+key+'(id: &str) -> String { format!('+format+', id) }');
      }
    }
  }

  const commit = member('commit');
  const writes = [];
  function collectWrites(node) {
    if (ts.isCallExpression(node) && node.expression.getText() === 'writeFileAtomic') writes.push(node);
    ts.forEachChild(node, collectWrites);
  }
  collectWrites(commit);
  required(writes.length === 2 && writes.every(call => call.arguments[0].getText() === 'path')
    && writes[0].arguments[1].getText() === 'String(document)' && writes[1].arguments[1].getText() === 'before', 'atomic restore');
  const modes = writes.map(call => {
    const options = call.arguments[2];
    required(ts.isObjectLiteralExpression(options) && options.properties.length === 1, 'atomic options');
    const mode = options.properties[0];
    required(ts.isPropertyAssignment(mode) && mode.name.getText() === 'mode' && ts.isNumericLiteral(mode.initializer), 'atomic mode');
    return Number(mode.initializer.getText());
  });
  required(modes[0] === modes[1] && Number.isInteger(modes[0]) && modes[0] <= 0o7777, 'restore mode');
  lines.push('pub(super) const WRITE_MODE: u32 = 0o'+modes[0].toString(8)+';');
  const missing = first(commit,node => ts.isBinaryExpression(node) && node.left.getText() === 'before' && ts.isStringLiteral(node.right));
  constant('MISSING_DOCUMENT', required(missing,'missing patch').right.text);
  const warn = first(commit,node => ts.isCallExpression(node) && node.expression.getText().endsWith('.logger.warn'));
  required(warn && ts.isStringLiteral(warn.arguments[0]), 'restore warning');
  constant('RESTORE_WARNING', warn.arguments[0].text);
  const lock = first(member('exclusive'),node => ts.isCallExpression(node) && node.expression.getText() === 'withFileLock');
  const path = required(lock,'file lock').arguments[0];
  required(ts.isCallExpression(path) && path.expression.getText() === 'join' && ts.isStringLiteral(path.arguments[1]), 'profile lock target');
  constant('LOCK_TARGET', path.arguments[1].text);
  const parent = first(member('entries'),node => ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.EqualsEqualsEqualsToken
    && node.left.getText().endsWith('fiber.entry?.id') && ts.isStringLiteral(node.right));
  constant('INCLUDE', required(parent,'parent include').right.text);
  const reader = required(context.statements.find(node => node.name?.text === 'readProfilePatches'), 'patch reader');
  lines.push('const LAYERS: [Layer; 4] = ['+layerNames(reader).map(name => 'Layer::'+name).join(', ')+'];', '');
  return lines.join('\n');
}

