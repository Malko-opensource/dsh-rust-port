import {execFileSync} from 'node:child_process';
import {readFileSync, writeFileSync} from 'node:fs';
import ts from 'typescript';

const [upstream, output] = process.argv.slice(2);
if (!upstream || !output) throw new Error('Provide the upstream Git checkout and Rust output path.');
const {revision} = JSON.parse(readFileSync(new URL('../upstream/baseline.json', import.meta.url), 'utf8'));
const sourcePath = 'packages/session/session-format-v3-to-v4/src/extension-identities.ts';
const source = execFileSync('git', ['-C', upstream, 'show', `${revision}:${sourcePath}`], {encoding:'utf8'});
const parsed = ts.createSourceFile(sourcePath, source, ts.ScriptTarget.Latest, true);
const declarations = parsed.statements.filter(ts.isVariableStatement).flatMap(s => [...s.declarationList.declarations]);
const vocabulary = declarations.find(d => ts.isIdentifier(d.name) && d.name.text === 'RELEASED_V3_EVENT_TYPES')?.initializer;
if (!vocabulary || !ts.isNewExpression(vocabulary) || vocabulary.expression.getText(parsed) !== 'Set'
    || vocabulary.arguments?.length !== 1 || !ts.isArrayLiteralExpression(vocabulary.arguments[0])) {
  throw new Error('The released V3 vocabulary must be a Set of string literals.');
}
const entries = vocabulary.arguments[0].elements.map(element => {
  if (!ts.isStringLiteral(element)) throw new Error('Unexpected V3 event vocabulary entry.');
  return element.text;
});
if (new Set(entries).size !== entries.length) throw new Error('Duplicate V3 event identity.');
const constants = entries.map(entry => `    ${JSON.stringify(entry)},`).join('\n');
writeFileSync(output, `// Generated from the pinned V3 event vocabulary.\npub(super) const EVENT_TYPES: &[&str] = &[\n${constants}\n];\n`);
