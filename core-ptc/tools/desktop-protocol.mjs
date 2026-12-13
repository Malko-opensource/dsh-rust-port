import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const desktopProtocolSource='apps/desktop/src/main.ts';
export const desktopProtocolTarget='desktop/src/shell_protocol_contract.rs';

export function desktopProtocolContract(bytes){
  const file=ts.createSourceFile(desktopProtocolSource,bytes.toString(),ts.ScriptTarget.Latest,true);
  if(file.parseDiagnostics.length)throw Error('Invalid desktop protocol source');
  let register,event;
  const one=(prior,node)=>{if(prior)throw Error('Duplicate desktop protocol owner');return node;};
  function visit(node){
    if(ts.isCallExpression(node)&&ts.isPropertyAccessExpression(node.expression)&&node.expression.expression.getText()==='app'){
      if(node.expression.name.text==='setAsDefaultProtocolClient')register=one(register,node);
      if(node.expression.name.text==='on'&&node.arguments[0]?.text==='open-url')event=one(event,node.arguments[1]);
    }
    ts.forEachChild(node,visit);
  }
  visit(file);
  const scheme=register?.arguments[0];
  const guard=register?.parent?.parent;
  const cond=guard?.expression;
  const right=cond?.right;
  if(!scheme||!ts.isStringLiteral(scheme)||!ts.isIfStatement(guard)||guard.elseStatement||
     !ts.isBinaryExpression(cond)||cond.operatorToken.kind!==ts.SyntaxKind.BarBarToken||cond.left.getText()!=='app.isPackaged'||
     !ts.isBinaryExpression(right)||right.operatorToken.kind!==ts.SyntaxKind.EqualsEqualsEqualsToken||
     !right.left.getText().startsWith('process.env.')||!ts.isStringLiteral(right.right))throw Error('Unmapped desktop scheme registration');
  const statements=event?.body?.statements;
  const rule=statements?.[1];
  const test=rule?.expression;
  const param=event?.parameters?.[1]?.name.getText();
  if(!param||statements?.length!==2||statements[0].getText()!==event.parameters[0].name.getText()+'.preventDefault()'||
     !ts.isIfStatement(rule)||rule.elseStatement||rule.thenStatement.getText()!=='focusPrimaryWindow()'||
     !ts.isBinaryExpression(test)||test.operatorToken.kind!==ts.SyntaxKind.BarBarToken)throw Error('Unmapped desktop protocol action');
  const urls=[test.left,test.right].map(eq=>{
    if(!ts.isBinaryExpression(eq)||eq.operatorToken.kind!==ts.SyntaxKind.EqualsEqualsEqualsToken||
       eq.left.getText()!==param||!ts.isStringLiteral(eq.right)||!eq.right.text.startsWith(scheme.text+'://'))
      throw Error('Unmapped desktop protocol URL');
    return eq.right.text;
  });
  return [
    'pub(super) const SCHEME: &str = '+rustString(scheme.text)+';',
    'pub(super) const DEVELOPMENT_FLAG: &str = '+rustString(right.left.getText().slice('process.env.'.length))+';',
    'pub(super) const DEVELOPMENT_VALUE: &str = '+rustString(right.right.text)+';',
    'pub(super) fn activates(url: &str) -> bool { matches!(url, '+urls.map(rustString).join(' | ')+') }','',
  ].join('\n');
}
