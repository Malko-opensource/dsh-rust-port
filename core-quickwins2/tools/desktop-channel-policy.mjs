import ts from 'typescript';
import {rustString} from './contracts.mjs';

// Lower the original channel loader after the native file reader classifies
// missing files and invalid fields. Keep the ready/missing policy independent.
export function channelPolicy(file) {
  const method = file.statements.find(n => ts.isClassDeclaration(n) && n.name.text === 'DesktopUpdateSettings')
    ?.members.find(n => n.name?.text === 'load');
  if (!method?.body) throw Error('Missing update channel loader');
  const variables = new Map(method.body.statements.filter(ts.isVariableStatement)
    .flatMap(n => [...n.declarationList.declarations].map(d => [d.name.text,d.initializer])));
  const missing = method.body.statements.find(s => ts.isIfStatement(s) && s.expression.getText(file) === "result.kind === 'missing'")
    ?.thenStatement?.expression;
  const mask = new Map();
  const bindings = new Map([
    ['DESKTOP_SETTINGS_VERSION','VERSION'], ['configVersion','config_version'], ['unlocked','unlocked'],
    ['result.fields.channel.value','channel_value.expect("validated channel")'],
    ['result.fields.channelUnlocked.value','unlocked_value.unwrap_or(false)'],
  ]);
  function lower(n) {
    if (ts.isStringLiteral(n)) return rustString(n.text);
    if (n.kind === ts.SyntaxKind.TrueKeyword || n.kind === ts.SyntaxKind.FalseKeyword) return n.getText(file);
    if (ts.isParenthesizedExpression(n)) return '(' + lower(n.expression) + ')';
    if (ts.isConditionalExpression(n)) return 'if ' + lower(n.condition) + ' { ' + lower(n.whenTrue) + ' } else { ' + lower(n.whenFalse) + ' }';
    if (ts.isBinaryExpression(n)) {
      const left=n.left.getText(file),op=n.operatorToken.kind;
      if (op === ts.SyntaxKind.AmpersandAmpersandToken) return lower(n.left) + ' && ' + lower(n.right);
      if (op === ts.SyntaxKind.EqualsEqualsEqualsToken) {
        if (left === 'result.document.version' && n.right.getText(file)==='DESKTOP_SETTINGS_VERSION') return 'versioned';
        if (ts.isStringLiteral(n.right) && n.right.text === 'valid') {
          if (left==='result.fields.channel.kind') return 'channel_value.is_some()';
          if (left==='result.fields.channelUnlocked.kind') return 'unlocked_value.is_some()';
        }
        if (left==='configVersion') return lower(n.left) + ' == ' + lower(n.right);
      }
    }
    if (bindings.has(n.getText(file))) return bindings.get(n.getText(file));
    throw Error('Unknown update channel expression ' + n.getText(file));
  }
  function project(n){
    if (!n) throw Error('Missing update channel expression');
    mask.set(n,'policyExpression');return lower(n);
  }
  if (!missing || !ts.isObjectLiteralExpression(missing)) throw Error('Missing unconfigured channel return');
  const fields = new Map(missing.properties.map(p => [p.name.text,p.initializer]));
  const absent = ['channel','unlocked','configVersion'].map(name => project(fields.get(name)));
  const output = [
    'pub(super) fn missing_channel()->super::ChannelSettings {',
    '    super::ChannelSettings { channel:'+absent[0]+', unlocked:'+absent[1]+', config_version:'+absent[2]+' }','}',
    "pub(super) fn channel_settings(versioned:bool,unlocked_value:Option<bool>,channel_value:Option<&'static str>)->super::ChannelSettings {",
    '    let config_version = ' + project(variables.get('configVersion')) + ';',
    '    let unlocked = ' + project(variables.get('unlocked')) + ';',
    '    let channel = ' + project(variables.get('channel')) + ';',
    '    super::ChannelSettings { channel, unlocked, config_version }','}',
  ].join('\n');
  return {mask,output};
}

