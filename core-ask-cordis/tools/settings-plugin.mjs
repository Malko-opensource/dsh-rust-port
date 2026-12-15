import ts from 'typescript';
import {posix} from 'node:path';
import {settingsViews} from './settings-views.mjs';

const dir='packages/client/ui-settings-general/src/client/';
export const settingsPluginPath=dir+'index.ts';
export const settingsPluginTarget='app/src/settings-views/plugin.js';
export const accountNoticeSource='packages/client/ui-settings-account/src/client/index.ts';

function accountNoticeInstall(source) {
  const tree=ts.createSourceFile(accountNoticeSource,source.toString(),ts.ScriptTarget.Latest,true);
  const apply=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==='apply');
  const slots=new Set();
  function visit(node) {
    if(ts.isCallExpression(node)&&node.expression.getText(tree)==='ctx.remoteAccess.whenAccess'
        &&node.arguments[0]?.getText(tree)==="'account/watch'") {
      const callback=node.arguments[1];
      const call=callback&&ts.isArrowFunction(callback)&&callback.body;
      if(call&&ts.isCallExpression(call)&&call.expression.getText(tree)==='ctx.slots.inject'
          &&ts.isStringLiteral(call.arguments[0])) slots.add(call.arguments[0].text);
    }
    ts.forEachChild(node,visit);
  }
  if(tree.parseDiagnostics.length||!apply)throw Error('Missing source account plugin');
  visit(apply);
  if(!slots.has('settings.notice')||!slots.has('shell.quota-notice'))throw Error('Account notice slots changed');
  return "import { installAccountNotices } from '../account-views/notices.js';";
}

// Preserve the service requirements and the order and lifetime of each registration.
export function settingsPlugin(source, accountSource) {
  const tsOptions={module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022,removeComments:true};
  const js=ts.transpileModule(source,{fileName:settingsPluginPath,compilerOptions:tsOptions}).outputText;
  const file=ts.createSourceFile(settingsPluginPath,js,ts.ScriptTarget.Latest,true);
  const links=new Map([
    ['@deepseek-ai/dsh-client-ui-slots/client','../client-modules/packages/client/ui-slots/src/client/index.js'],
    ['@deepseek-ai/dsh-client-store','../ported/packages/client/store/src/index.ts'],
    ['@deepseek-ai/dsh-client-ui-primitives/client','../primitives/modal-layer.ts'],
    ['./SettingsRoot.tsx','./SettingsRoot/index.js'],
    ['./settings-document-store.ts','../client-modules/'+dir+'settings-document-store.js'],
    ...['group-order','shell-store','desktop-channel-source','desktop-update-source','locales']
      .map(key=>['./'+key+'.ts','../ported/'+dir+key+'.ts']),
    ...settingsViews.map(path=>['./'+posix.basename(path),'./'+posix.basename(path,'.tsx')+'/index.js']),
  ]);
  const imports=[],body=[],targets=new Set();
  let apply=false,inject=false;
  for(const n of file.statements) {
    if(ts.isImportDeclaration(n)||ts.isExportDeclaration(n)) {
      const spec=n.moduleSpecifier?.text;
      const target=links.get(spec);
      if(!target)throw Error('Unresolved settings import '+spec);
      const declaration=n.getText(file);
      imports.push(declaration.slice(0,n.moduleSpecifier.getStart(file)-n.getStart(file))+JSON.stringify(target)+';');
      targets.add(posix.join(posix.dirname(settingsPluginTarget),target));continue;
    }
    if(ts.isFunctionDeclaration(n)&&n.name.text==='apply'&&n.parameters.length===1&&n.parameters[0].name.text==='ctx') {
      body.push(n.getText(file));apply=true;continue;
    }
    if(ts.isVariableStatement(n)&&n.declarationList.declarations.length===1) {
      const name=n.declarationList.declarations[0].name.text;
      if(name==='NS'||name==='inject') {body.push(n.getText(file));if(name==='inject')inject=true;continue;}
    }
    throw Error('Unmapped settings entry '+n.getText(file).slice(0,60));
  }
  if(!apply||!inject)throw Error('Unmapped settings service or view contract');
  imports.push(accountNoticeInstall(accountSource));
  targets.add('app/src/account-views/notices.js');
  const index=body.findIndex(value=>value.startsWith('export function apply(ctx) {'));
  if(index<0)throw Error('Unmapped settings account notice mount');
  body[index]=body[index].replace('export function apply(ctx) {','export function apply(ctx) {\n    installAccountNotices(ctx);');
  return {code:imports.concat(body).join('\n')+'\n',targets:[...targets]};
}
