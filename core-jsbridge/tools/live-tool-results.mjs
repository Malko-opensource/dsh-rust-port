import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const liveToolSource = 'packages/client/ui-trajectory/src/index.ts';
export const liveToolTarget = 'runtime/src/host_stream/tool_results_contract.rs';

export function liveToolContract(raw) {
  const source=ts.createSourceFile(liveToolSource,raw.toString(),ts.ScriptTarget.Latest,true);
  function require(value, label) {
    if (!value) throw Error('Unsupported live tool results '+label);
    return value;
  }
  const owner=require(!source.parseDiagnostics.length&&source.statements.find(node=>
    ts.isClassDeclaration(node)&&node.name?.text==='SessionToolResults'),'owner');
  const init=require(owner.members.find(ts.isConstructorDeclaration)?.body,'constructor');
  const superCall=init.statements[0]?.expression;
  require(ts.isCallExpression(superCall)&&superCall.expression.kind===ts.SyntaxKind.SuperKeyword&&
    superCall.arguments.length===3&&ts.isStringLiteral(superCall.arguments[1]),'service binding');
  const namespace=superCall.arguments[2];
  require(ts.isObjectLiteralExpression(namespace)&&namespace.properties.length===1&&
    ts.isPropertyAssignment(namespace.properties[0])&&namespace.properties[0].name.getText()==='namespace'&&
    ts.isStringLiteral(namespace.properties[0].initializer),'namespace');
  const method=require(owner.members.find(node=>ts.isMethodDeclaration(node)&&node.name.getText()==='watch'),'watch method');
  require(method.asteriskToken&&method.parameters.length===2&&method.modifiers?.some(node=>
    ts.isDecorator(node)&&node.expression.getText()==="Remote({ mode: 'stream' })"),'stream mode');
  const requireSource=(node,fragments)=> {
    const body=node.getText().replace(/\s+/gu,' ');
    let after=0;
    for (const fragment of fragments) {
      const index=body.indexOf(fragment,after);
      require(index>=after,fragment);
      after=index+fragment.length;
    }
  };
  requireSource(init,["ctx.on('tools/result'",'if (result.isError || session === undefined || ctx.sessions.get(session.id) !== session) return',
    'state.values.set(exec.callId, result.value)','state.values.size <= config.maxResultsPerSession',
    "ctx.on('session/event'",'state.values.delete(callId)','state.values.set(event.seq, value)',
    "ctx.on('session/disposed'",'this.results.delete(session)','state.values.clear()']);
  requireSource(method,['AbortSignal.any([signal, this.lifetime.signal])','this.forRequest(request)',
    'state.listeners.add(changed)','state.values.get(request.seq)',
    'value === undefined ? { available: false } : { available: true, value }',
    'await update.promise','state.listeners.delete(changed)']);
  return [
    '// Generated from the pinned live tool result stream service.',
    'pub(super) const ENDPOINT: &str = '+rustString(namespace.properties[0].initializer.text+'/'+method.name.getText())+';',
    'pub(super) const SERVICE: &str = '+rustString(superCall.arguments[1].text)+';',
    '',
  ].join('\n');
}
