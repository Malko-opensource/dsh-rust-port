import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const desktopDevtoolsSource='apps/desktop/src/main.ts';
export const desktopDevtoolsTarget='desktop/src/shell_devtools_contract.rs';

export function desktopDevtoolsContract(bytes){
  const file=ts.createSourceFile(desktopDevtoolsSource,bytes.toString(),ts.ScriptTarget.Latest,true);
  const main=file.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text==='main');
  const definition=main?.body?.statements.filter(ts.isVariableStatement)
    .flatMap(s=>[...s.declarationList.declarations]).find(d=>d.name.getText()==='development');
  if(file.parseDiagnostics.length||definition?.initializer?.getText()!=='!app.isPackaged')
    throw Error('Unmapped desktop development owner');
  const guards=new Set();
  let flag,disabled;
  function visit(n){
    if(ts.isCallExpression(n)&&n.expression.getText()==='window.webContents.openDevTools'){
      const field=n.arguments[0]?.properties?.[0];
      const stmt=n.parent.parent.parent;
      const condition=stmt.expression;
      if(n.arguments.length!==1||n.arguments[0].properties?.length!==1||!field?.initializer||
        field.name.getText()!=='mode'||field.initializer.text!=='detach'||!ts.isIfStatement(stmt)||
        stmt.thenStatement.statements?.length!==1||stmt.elseStatement||
        !ts.isBinaryExpression(condition)||condition.operatorToken.kind!==ts.SyntaxKind.AmpersandAmpersandToken||
        !ts.isBinaryExpression(condition.right)||condition.right.operatorToken.kind!==ts.SyntaxKind.ExclamationEqualsEqualsToken||
        !ts.isPropertyAccessExpression(condition.right.left)||condition.right.left.expression.getText()!=='process.env'||
        !ts.isStringLiteral(condition.right.right))throw Error('Unmapped desktop DevTools call');
      const owner=condition.left;
      const guard=owner.getText();
      const nextFlag=condition.right.left.name.text,nextDisabled=condition.right.right.text;
      if(!['activate && development','window !== undefined && development'].includes(guard)||
        guards.has(guard)||(flag!==undefined&&(flag!==nextFlag||disabled!==nextDisabled)))throw Error('Unmapped desktop DevTools guard');
      guards.add(guard);flag=nextFlag;disabled=nextDisabled;
    }
    ts.forEachChild(n,visit);
  }
  visit(main);
  if(guards.size!==2)throw Error('Missing desktop DevTools owner or activation');
  return [
    'pub(super) const SWITCH: &str = '+rustString(flag)+';',
    'pub(super) fn enabled(value: Option<&std::ffi::OsStr>) -> bool {',
    '    value != Some(std::ffi::OsStr::new('+rustString(disabled)+'))',
    '}', '',
  ].join('\n');
}
