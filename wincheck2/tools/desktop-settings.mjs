import {channelPolicy} from './desktop-channel-policy.mjs';
import ts from 'typescript';
import {createHash} from 'node:crypto';
import {rustString} from './contracts.mjs';

const prefix = 'apps/desktop/src/';
export const settingsPaths = ['settings-file.ts', 'settings.ts', 'update-settings.ts'].map(name => prefix + name);
const reviewed = ['5c3685f96145a363569e01f8db764ec6454deca50df29e639d3200289532df69', 'b9a94a2d9ae284637834a455f55cfe5b03ca482364dc6b4ac98455b151b4fdc1', '859ce7d70bce048ab91d2bd5e5dcf894e4b37fd90ed9431fc533ad01a0603588'];

export function desktopSettingsContract(sources) {
  const files = settingsPaths.map(path => {
    const file = ts.createSourceFile(path, sources.get(path).toString(), ts.ScriptTarget.Latest, true);
    if (file.parseDiagnostics.length) throw Error('Invalid desktop settings module ' + path);
    return file;
  });
  const [store] = files;
  const declarations = new Map(store.statements.filter(ts.isVariableStatement)
    .flatMap(s => Array.from(s.declarationList.declarations, d => [d.name.getText(store), d.initializer])));
  const version = declarations.get('DESKTOP_SETTINGS_VERSION')?.expression;
  const schema = declarations.get('preferencesSchema')?.arguments?.[0];
  const channel = schema?.properties?.find(p => p.name?.text === 'channel')?.initializer?.arguments?.[0];
  const path = store.statements.find(s => ts.isFunctionDeclaration(s) && s.name?.text === 'desktopSettingsPath')
    ?.body?.statements[0]?.expression?.arguments?.slice(1);
  if (!version || !ts.isStringLiteral(version) || !channel || !ts.isArrayLiteralExpression(channel)
      || channel.elements.some(n => !ts.isStringLiteral(n)) || !path?.length
      || path.some(n => !ts.isStringLiteral(n) || !/^[\w-]+(?:\.[\w-]+)*$/.test(n.text))) {
    throw Error('Unknown desktop settings schema or path');
  }
  const channels = channel.elements.map(n => n.text);
  if (!channels.includes('stable') || !channels.includes('nightly') || new Set(channels).size !== channels.length)
    throw Error('Unsupported desktop channel migration');
  // Fingerprint the reviewed mutation, diagnostic and fallback control flow.
  // Mask the source inputs that the Rust generator consumes independently.
  const replace = new Map([[version, '"VERSION"'], [channel, '["CHANNELS"]'], ...path.map(n => [n, '"PATH"'])]);
  const policy = channelPolicy(files[2]);
  const masks = [replace,new Map(),policy.mask];
  for (const [index,file] of files.entries()) {
    let source = file.text;
    for (const [node,value] of [...masks[index]].sort(([a],[b]) => b.pos-a.pos))
      source = source.slice(0,node.getStart(file)) + value + source.slice(node.end);
    const tree = ts.createSourceFile(file.fileName, source, ts.ScriptTarget.Latest, true);
    const digest = createHash('sha256').update(ts.createPrinter({removeComments:true,newLine:ts.NewLineKind.LineFeed}).printFile(tree)).digest('hex');
    if (digest !== reviewed[index]) throw Error('Unreviewed settings operation in ' + file.fileName + ' ' + digest);
  }
  return [
    'pub const VERSION:&str=' + rustString(version.text) + ';',
    'pub const CHANNELS:&[&str]=&[' + channels.map(rustString).join(',') + '];',
    'pub const PATH:&[&str]=&[' + path.map(n => rustString(n.text)).join(',') + '];',
    policy.output,
  ].join('\n') + '\n';
}

