import ts from 'typescript';

export const nativeGatewayTarget = 'app/src/gateway/client/index.js';

// Keep the pinned Gateway's own socket owner, including its start, reconnect,
// events and disposal, when the native carrier handles just workspaceFiles/changes.
export function withNativeDocumentStream(source) {
  const tree = ts.createSourceFile(nativeGatewayTarget, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.JS);
  const owner = tree.statements.find(node => ts.isClassDeclaration(node) && node.name?.text === 'ClientRemoteService');
  const method = owner?.members.find(node => ts.isMethodDeclaration(node) && node.name.text === 'openRemoteStream');
  const locals = method?.body.statements.filter(ts.isVariableStatement)
    .flatMap(stmt => [...stmt.declarationList.declarations]).filter(node => node.name.text === 'local');
  const call = locals?.[0]?.initializer;
  if (tree.parseDiagnostics.length || locals?.length !== 1 || !call || !ts.isCallExpression(call) || !call.questionDotToken ||
      call.expression.getText(tree) !== 'connection.rpc.open' || call.arguments.length !== 5 ||
      call.arguments[0].text !== '/api' || !['endpoint','payload','signal','uplink'].every((arg, i) => call.arguments[i+1].text === arg))
    throw Error('Unrecognized Gateway stream dispatch');
  const hook = 'nativeDocumentStreams.get(connection.rpc)?.(' + call.arguments.map(arg => arg.getText(tree)).join(', ') + ', connection.generation)';
  return 'import {nativeDocumentStreams} from "../../native-document-stream.js";\n' +
    source.slice(0, call.getStart(tree)) + hook + ' ?? ' + source.slice(call.getStart(tree));
}
