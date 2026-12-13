import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import ts from 'typescript';

const [upstream, output] = process.argv.slice(2);
if (!upstream || !output) throw new Error('Provide the upstream Git checkout and Rust output path.');
const { revision } = JSON.parse(readFileSync(new URL('../upstream/baseline.json', import.meta.url), 'utf8'));

function parseDeclaration(file, name) {
  const path = `packages/session/${file}`;
  const source = execFileSync('git', ['-C', upstream, 'show', `${revision}:${path}`], { encoding: 'utf8' });
  const ast = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true);
  const declarations = ast.statements.filter(ts.isVariableStatement).flatMap(node => [...node.declarationList.declarations]);
  const expression = declarations.find(node => ts.isIdentifier(node.name) && node.name.text === name)?.initializer;
  if (!expression) throw new Error(`Missing declaration ${name} in ${path}`);
  return expression;
}

function stringArray(node) {
  if (!node || !ts.isArrayLiteralExpression(node) || !node.elements.every(ts.isStringLiteral)) {
    throw new Error('Expected an array of string literals.');
  }
  return node.elements.map(element => element.text);
}

function dispositionTable(node, functionName, spreadName) {
  const [table] = node.arguments ?? [];
  if (!ts.isCallExpression(node) || node.expression.getText() !== 'Object.freeze' || !table || !ts.isObjectLiteralExpression(table)) {
    throw new Error('Expected a frozen disposition table.');
  }
  const entries = new Map();
  let spread = false;
  for (const property of table.properties) {
    if (ts.isSpreadAssignment(property) && property.expression.getText() === spreadName && !spread) {
      spread = true;
      continue;
    }
    if (!ts.isPropertyAssignment(property) || !ts.isStringLiteral(property.name)
        || !ts.isCallExpression(property.initializer) || property.initializer.expression.getText() !== functionName
        || entries.has(property.name.text)) {
      throw new Error(`Unexpected disposition entry ${property.getText()}`);
    }
    entries.set(property.name.text, property.initializer.arguments.map(stringArray));
  }
  if (spread !== Boolean(spreadName)) throw new Error('Unexpected retained disposition spread.');
  return entries;
}

const v0 = dispositionTable(
  parseDeclaration('session-format-v0-to-v1/src/dispositions.ts', 'RELEASED_V0_EVENT_DISPOSITIONS'), 'disposition',
);
const v2File = 'session-format-v1-to-v2/src/dispositions.ts';
const v2 = new Map(v0);
const retained = parseDeclaration(v2File, 'retained');
const filter = retained.arguments?.[0]?.arguments?.[0];
if (!filter || !ts.isArrowFunction(filter)) throw new Error('Expected the retained disposition filter.');
function removeExcluded(node) {
  if (ts.isParenthesizedExpression(node)) return removeExcluded(node.expression);
  if (ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.AmpersandAmpersandToken) {
    removeExcluded(node.left);
    removeExcluded(node.right);
    return;
  }
  if (!ts.isBinaryExpression(node) || node.operatorToken.kind !== ts.SyntaxKind.ExclamationEqualsEqualsToken
      || node.left.getText() !== 'type' || !ts.isStringLiteral(node.right) || !v2.delete(node.right.text)) {
    throw new Error('Unexpected retained disposition exclusion.');
  }
}
removeExcluded(filter.body);
const replacements = dispositionTable(
  parseDeclaration(v2File, 'RELEASED_V2_EVENT_DISPOSITIONS'), 'defineReleasedPayloadDisposition', 'retained',
);
for (const [key, fields] of replacements) v2.set(key, fields);

const payload = 'session-format-v2-to-v3/src/payload.ts';
let rust = '// Generated from the pinned released event dispositions.\n';
const list = values => `&[${values.map(value => JSON.stringify(value)).join(', ')}]`;
for (const name of ['SURFACE_TYPES', 'SOURCE_KINDS', 'CONTENT_KINDS']) {
  const node = parseDeclaration(payload, name);
  if (!ts.isNewExpression(node) || node.expression.getText() !== 'Set' || node.arguments?.length !== 1) {
    throw new Error(`Expected a Set for ${name}.`);
  }
  rust += `pub(super) const ${name}: &[&str] = ${list(stringArray(node.arguments[0]))};\n`;
}
rust += 'pub(super) type PayloadFields = (&\'static str, &\'static [&\'static str], &\'static [&\'static str]);\n';
for (const [name, entries] of [['V0_V1', v0], ['V2', v2]]) {
  rust += `#[rustfmt::skip]\npub(super) const ${name}: &[PayloadFields] = &[\n`;
  for (const [kind, [required, optional = []]] of entries) {
    rust += `    (${JSON.stringify(kind)}, ${list(required)}, ${list(optional)}),\n`;
  }
  rust += '];\n';
}
writeFileSync(output, rust);
