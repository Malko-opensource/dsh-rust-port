import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import ts from 'typescript';
import { partialScalarDeclarations } from './language.mjs';

const [upstream, output] = process.argv.slice(2);
if (!upstream || !output) throw new Error('Provide the upstream Git checkout and Rust output path.');
const { revision } = JSON.parse(readFileSync(new URL('../upstream/baseline.json', import.meta.url), 'utf8'));
const readSource = path => execFileSync('git', ['-C', upstream, 'show', `${revision}:${path}`], { encoding: 'utf8' });
const read = path => readSource('packages/llm/' + path);
const parse = path => ts.createSourceFile(path, read(path), ts.ScriptTarget.Latest, true);
const declarations = ast => ast.statements.filter(ts.isVariableStatement).flatMap(statement => [...statement.declarationList.declarations]);
const initializer = (ast, name) => declarations(ast).find(node => node.name.getText(ast) === name)?.initializer;
const literal = (node, label) => {
  if (!node || !ts.isStringLiteral(node)) throw new Error(`Expected a string literal for ${label}`);
  return node.text;
};
const api = parse('llm-deepseek/src/messages-api.ts');
const adapter = parse('llm-deepseek/src/adapter.ts');
const attribution = parse('llm/src/attribution.ts');
const config = parse('llm-deepseek/src/config.ts');
const keyRoute = parse('llm-deepseek-api-key/src/index.ts');
const app = initializer(attribution, 'APP_IDENTITY');
if (!app || !ts.isObjectLiteralExpression(app)) throw new Error('Expected APP_IDENTITY object.');
const property = (object, name) => object.properties.find(node =>
  ts.isPropertyAssignment(node) && (ts.isStringLiteral(node.name) || ts.isIdentifier(node.name)) && node.name.text === name)?.initializer;
const product = literal(property(app, 'product'), 'APP_IDENTITY.product');
const home = literal(property(app, 'url'), 'APP_IDENTITY.url');
const { version } = JSON.parse(read('llm/package.json'));
if (typeof version !== 'string' || !version) throw new Error('Expected attribution version.');
const anthropicVersions = [];
function visit(node) {
  if (ts.isPropertyAssignment(node) && ts.isStringLiteral(node.name) && node.name.text === 'anthropic-version') {
    anthropicVersions.push(literal(node.initializer, 'anthropic-version'));
  }
  ts.forEachChild(node, visit);
}
visit(adapter);
if (anthropicVersions.length !== 1) throw new Error('Expected one Messages version header.');
const values = {
  API_KEY_PROVIDER: literal(initializer(keyRoute, 'PROVIDER'), 'PROVIDER'),
  BASE_URL_ENV: literal(initializer(config, 'BASE_URL_ENV'), 'BASE_URL_ENV'),
  USER_AGENT: `${product}/${version} (+${home})`,
  ANTHROPIC_VERSION: anthropicVersions[0],
  MESSAGES_FILES_BETA: literal(initializer(api, 'MESSAGES_FILES_BETA'), 'MESSAGES_FILES_BETA'),
  MESSAGES_TOOL_CHANGES_BETA: literal(initializer(api, 'MESSAGES_TOOL_CHANGES_BETA'), 'MESSAGES_TOOL_CHANGES_BETA'),
};
const rust = Object.entries(values).map(([key, value]) => `pub(super) const ${key}: &str = ${JSON.stringify(value)};`);
for (const [path, members] of [
  ['packages/identity/anonymous-user-id/src/index.ts', ['ANONYMOUS_USER_ID_FILE_NAME']],
  ['packages/llm/llm-deepseek/src/request-pricing.ts', [
    'DEFAULT_MAX_REQUEST_FILES_BYTES', 'DEFAULT_MAX_IMAGES_PER_REQUEST',
    'DEFAULT_LOW_DETAIL_IMAGE_PIXEL_BUDGET', 'DEFAULT_REQUEST_IMAGE_TARGET_BYTES',
    'REQUEST_IMAGE_MAX_DIMENSION',
  ]],
]) {
  const part = partialScalarDeclarations(path, readSource(path));
  for (const name of members) {
    const declaration = part?.code.split('\n').find(line => line.startsWith(`pub const C_${name}:`));
    if (!declaration) throw Error(`Missing request scalar ${path}::${name}`);
    rust.push(declaration.replace('pub const', 'pub(super) const'));
  }
}
writeFileSync(output, `// Generated from the pinned Messages transport, attribution and request declarations.\n${rust.join('\n')}\n`);
