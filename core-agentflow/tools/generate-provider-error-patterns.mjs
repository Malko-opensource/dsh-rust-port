import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import ts from 'typescript';

const [upstream, output] = process.argv.slice(2);
if (!upstream || !output) throw new Error('Provide the upstream Git checkout and Rust output path.');
const { revision } = JSON.parse(readFileSync(new URL('../upstream/baseline.json', import.meta.url), 'utf8'));
const path = 'packages/llm/llm/src/error.ts';
const source = execFileSync('git', ['-C', upstream, 'show', `${revision}:${path}`], { encoding: 'utf8' });
const ast = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true);
const declarations = ast.statements.filter(ts.isVariableStatement).flatMap(node => [...node.declarationList.declarations]);

function patternText(node) {
  if (ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.PlusToken) {
    return patternText(node.left) + patternText(node.right);
  }
  if (ts.isTaggedTemplateExpression(node) && node.tag.getText(ast) === 'String.raw'
      && ts.isNoSubstitutionTemplateLiteral(node.template)) return node.template.getText(ast).slice(1, -1);
  throw new Error('Unsupported provider error pattern expression.');
}

function regex(node) {
  if (ts.isRegularExpressionLiteral(node)) {
    const literal = node.getText(ast);
    if (!literal.endsWith('/i')) throw new Error('Expected a case-insensitive JS regex.');
    return literal.slice(1, -2);
  }
  if (ts.isIdentifier(node)) {
    const initializer = declarations.find(entry => entry.name.getText(ast) === node.text)?.initializer;
    if (initializer && ts.isNewExpression(initializer) && initializer.expression.getText(ast) === 'RegExp'
        && initializer.arguments?.length === 2 && initializer.arguments[1].getText(ast) === "'i'") {
      return patternText(initializer.arguments[0]);
    }
  }
  throw new Error('Unsupported provider classifier regex.');
}

function extract(node) {
  if (ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.BarBarToken) {
    return [...extract(node.left), ...extract(node.right)];
  }
  if (ts.isCallExpression(node) && ts.isPropertyAccessExpression(node.expression)
      && node.expression.name.text === 'test' && node.arguments.length === 1
      && node.arguments[0].getText(ast) === 'detail') return [regex(node.expression.expression)];
  throw new Error('Unsupported provider classifier expression.');
}

let rust = '// Generated from the pinned provider error classifiers.\n';
for (const [name, symbol] of [['isContextWindowExceededError', 'CONTEXT'], ['isQuotaExceededError', 'QUOTA']]) {
  const func = ast.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === name);
  const statements = func?.body?.statements;
  if (statements?.length !== 1 || !ts.isReturnStatement(statements[0]) || !statements[0].expression) {
    throw new Error(`Unsupported provider classifier body: ${name}`);
  }
  const expressions = extract(statements[0].expression);
  rust += `pub(super) const ${symbol}: &[&str] = &[\n`;
  for (const expression of expressions) {
    rust += `    ${JSON.stringify('(?i)' + expression.replace(/\\b/g, String.raw`(?-u:\b)`))},\n`;
  }
  rust += '];\n';
}
writeFileSync(output, rust);
