import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const configurationMain='apps/desktop/src/main.ts';
export const configurationCopy='apps/desktop/src/update-configuration.ts';
export const configurationTarget='desktop/src/update_configuration_contract.rs';

function parse(path,raw){
  const f=ts.createSourceFile(path,raw.toString(),ts.ScriptTarget.Latest,true);
  if(f.parseDiagnostics.length)throw Error('Invalid configuration prompt source: '+path);
  return f;
}
function find(root,predicate){
  const nodes=[];
  function visit(n){if(predicate(n))nodes.push(n);ts.forEachChild(n,visit);}
  visit(root);
  if(nodes.length!==1)throw Error('Missing or ambiguous configuration prompt binding');
  return nodes[0];
}
const member=(obj,key)=>obj?.properties?.find(p=>ts.isPropertyAssignment(p)&&p.name.getText()===key)?.initializer;
const number=node=>node&&ts.isNumericLiteral(node)?Number(node.text):undefined;
const localeField=(node,root)=>{
  if(!node||!ts.isPropertyAccessExpression(node)||node.expression.getText()!==root)throw Error('Unmapped configuration locale expression');
  return node.name.text;
};
export function desktopConfigurationPrompt(main,copy){
  const root=parse(configurationMain,main);
  const renderer=find(root,n=>ts.isVariableDeclaration(n)&&n.name.getText()==='showConfigurationError');
  const loop=find(renderer,n=>ts.isWhileStatement(n));
  if(loop.expression.getText()!=='channelState?.error !== undefined')throw Error('Unmapped configuration suspension');
  const call=find(loop,n=>ts.isCallExpression(n)&&n.expression.getText()==='ordinaryMessageBox');
  const config=call.arguments[0],spread=config.properties?.find(ts.isSpreadAssignment)?.expression;
  const reload=number(member(spread,'defaultId')),cancel=number(member(spread,'cancelId'));
  const reveal=number(member(member(spread,'keepOpenAction'),'index'));
  const labels=member(spread,'buttons')?.elements?.map(n=>localeField(n,'locale.messages'));
  const reloadAction=member(spread,'action');
  const revealAction=member(spread,'keepOpenAction');
  find(reloadAction,n=>ts.isCallExpression(n)&&n.expression.getText()==='channelSettings.load');
  const revealCall=find(revealAction,n=>ts.isCallExpression(n)&&n.expression.getText()==='shell.showItemInFolder');
  const exit=find(loop,n=>ts.isIfStatement(n)&&n.expression.getText().startsWith('result.response'));
  if(!labels||labels.length!==3||new Set([reload,cancel,reveal]).size!==3||
    ![reload,cancel,reveal].every(i=>Number.isInteger(i)&&i>=0&&i<labels.length)||
    number(member(reloadAction,'index'))!==reload||revealCall.arguments[0]?.getText()!=='channelSettings.path'||
    exit.expression.getText()!=='result.response !== '+reload)throw Error('Unmapped configuration prompt button behavior');
  const message=member(config,'message');
  if(message?.expression?.getText()!=='configurationMessage'||message.arguments.map(n=>n.getText()).join(',')!=='channelState.error,locale.messages')
    throw Error('Unmapped configuration message');
  const words=parse(configurationCopy,copy);
  const format=find(words,n=>ts.isFunctionDeclaration(n)&&n.name?.text==='configurationMessage');
  const key=find(format,n=>ts.isVariableDeclaration(n)&&n.name.getText()==='key').initializer?.expression;
  if(!key||!ts.isObjectLiteralExpression(key)||format.body.statements.at(-1)?.expression?.getText()!=='messages[key[reason]]')
    throw Error('Unmapped configuration message map');
  const cases=key.properties.map(p=>{
    if(!ts.isPropertyAssignment(p)||!ts.isIdentifier(p.name)||!ts.isStringLiteral(p.initializer))throw Error('Unmapped configuration message property');
    return '        '+rustString(p.name.text)+' => m.'+p.initializer.text+',';
  });
  return [
    'use ported_runtime::desktop_locale::DesktopMessages;',
    'pub(super) const RELOAD: usize = '+reload+';',
    'pub(super) const REVEAL: usize = '+reveal+';',
    'pub(super) fn copy(reason: &str, m: &DesktopMessages) -> (&\'static str, &\'static str, [&\'static str; 3]) {',
    '    let message = match reason {',...cases,'        _ => m.updateConfigurationFailed,','    };',
    '    (m.'+localeField(member(config,'title'),'locale.messages')+', message, ['+labels.map(k=>'m.'+k).join(', ')+'])','}','',
  ].join('\n');
}
