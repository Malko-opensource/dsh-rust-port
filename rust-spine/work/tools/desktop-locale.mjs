import ts from 'typescript';
import {createHash} from 'node:crypto';
import {rustString} from './contracts.mjs';

export const localePath = 'apps/desktop/src/locale.ts';
export const cachePath = 'apps/desktop/src/locale-cache.ts';

function sourceTree(path, input) {
  const tree = ts.createSourceFile(path, input.toString(), ts.ScriptTarget.Latest, true);
  if (tree.parseDiagnostics.length) throw Error('Invalid desktop locale source: ' + path);
  return tree;
}

function checkShape(nodes, tree, expected) {
  const printer = ts.createPrinter({removeComments:true});
  const shape = nodes.map(node => printer.printNode(ts.EmitHint.Unspecified, node, tree)).join('\n');
  const hash = createHash('sha256').update(shape).digest('hex');
  if (hash !== expected) throw Error('Unreviewed locale behavior in ' + tree.fileName + ': ' + hash);
}

export function desktopLocaleContract(sources) {
  const tree = sourceTree(localePath, sources.get(localePath));
  const cache = sourceTree(cachePath, sources.get(cachePath));
  const declarations = new Map();
  const behavior = [];
  for (const node of tree.statements) {
    const decl = ts.isVariableStatement(node) && node.declarationList.declarations.length === 1
      && node.declarationList.declarations[0];
    if (!decl || !ts.isIdentifier(decl.name) || decl.name.text === 'dictionaries') {
      behavior.push(node);
      continue;
    }
    const language = decl.name.text;
    let init = decl.initializer;
    if (init && ts.isSatisfiesExpression(init) && ['DesktopMessages', 'Record<keyof typeof en, string>'].includes(init.type.getText())) init = init.expression;
    if (init && ts.isAsExpression(init) && init.type.getText() === 'const') init = init.expression;
    if (!/^[a-z]{2}$/.test(language) || !node.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword)
      || !(node.declarationList.flags & ts.NodeFlags.Const)
      || !init || !ts.isObjectLiteralExpression(init)) throw Error('Unreviewed locale dictionary ' + language);
    const fields = new Map();
    for (const field of init.properties) {
      if (!ts.isPropertyAssignment(field) || !ts.isIdentifier(field.name)
        || !/^[a-z][A-Za-z0-9]*$/.test(field.name.text) || !ts.isStringLiteralLike(field.initializer)
        || fields.has(field.name.text)) throw Error('Unreviewed locale field in ' + language);
      fields.set(field.name.text, field.initializer.text);
    }
    if (declarations.has(language)) throw Error('Duplicate language ' + language);
    declarations.set(language, fields);
  }
  checkShape(behavior, tree, 'aee0f6f29289e526fa9342774416b424cece1a19b823f73e7d95cc5b73377b77');
  checkShape(cache.statements, cache, '2f6383a42f174ab3eb9392aa335100f672878cab663f0e57238e0ea36a2644f1');
  const list = behavior.find(n => ts.isVariableStatement(n)).declarationList.declarations[0].initializer;
  const langs = list.properties.map(p => p.name.text);
  if (langs.length !== declarations.size || langs.some(lang => !declarations.has(lang))) throw Error('Unregistered desktop locale');
  const keys = [...declarations.get('en').keys()];
  const output = ['// Generated from the pinned desktop locale dictionaries and cache.',
    '#[allow(non_snake_case)]', '#[derive(Debug, serde::Serialize)]', 'pub struct DesktopMessages {',
    ...keys.map(key => '    pub ' + key + ": &'static str,"), '}'];
  for (const lang of langs) {
    const fields = declarations.get(lang);
    if (keys.length !== fields.size || keys.some(key => !fields.has(key))) throw Error('Mismatched locale fields in ' + lang);
    output.push('pub static ' + lang.toUpperCase() + ': DesktopMessages = DesktopMessages {',
      ...keys.map(key => '    ' + key + ': ' + rustString(fields.get(key)) + ','), '};');
  }
  output.push('pub(super) const DICTIONARIES: &[(&str, DesktopLocale)] = &[',
    ...langs.map(lang => '    (' + rustString(lang) + ', DesktopLocale { id: ' + rustString(lang === 'zh' ? 'zh-CN' : lang)
      + ', messages: &' + lang.toUpperCase() + ' }),'), '];');
  const location = /readFileSync\(join\(userData, '([^'/]+)', '([^'/]+)'\)/.exec(cache.text);
  const modes = [...cache.text.matchAll(/mode: (0o[0-7]+)/g)].map(match => match[1]);
  if (!location || modes.length !== 2) throw Error('Unsupported desktop locale cache location or mode');
  output.push('pub(super) const CACHE: [&str; 2] = [' + location.slice(1).map(rustString).join(', ') + '];',
    '#[cfg(unix)]', 'pub(super) const DIRECTORY_MODE: u32 = ' + modes[0] + ';',
    '#[cfg(unix)]', 'pub(super) const FILE_MODE: u32 = ' + modes[1] + ';');
  return output.join('\n') + '\n';
}
