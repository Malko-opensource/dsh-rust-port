import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import ts from 'typescript';

const blobs = {
  'packages/api/gateway/src/index.ts':'7d154e4d0661c75239ac4bdd1152d7371c609aad',
  'packages/api/gateway/src/stream-protocol.ts':'d087ed92d6f9231cb30d4e4b1e403261cf168990',
  'packages/api/workspace-controller/src/index.ts':'f275eb3d121b1f69dc47de1d096c56bcbfd5d09c',
  'packages/api/workspace-controller/src/feed.ts':'d540c89eda4525bd7974d698a29bb44ad39d6b59',
  'packages/util/deque/src/index.ts':'8d117b749980fbc413b4ff1a549cbc920949fd2d',
  'packages/util/error/src/index.ts':'dac2a1b412ef58c201fe107b6a08514f53be4ac7',
  'packages/util/values/src/index.ts':'91a3ba89ba37c15d4b08648b3137b9e40ee78f35',
  'packages/typert/protocol/src/json-value.ts':'4408d736cedbdae0938e914d565348538ac01f98',
  'packages/typert/protocol/src/remote-error.ts':'476787eab95855ff8806d797687464e2f5c0139a',
};

export function hostStreamOracleModule() {
  const sources = Object.keys(blobs).map(path => {
    const raw = readFileSync(new URL('../upstream/adapters/'+path,import.meta.url));
    assert.equal(createHash('sha1').update('blob '+raw.length+'\0').update(raw).digest('hex'),blobs[path],path);
    return ts.createSourceFile(path,raw.toString(),ts.ScriptTarget.Latest,true);
  });
  const [gateway,protocol,workspace,feed,deque,error,values,json,remote] = sources;
  function named(ast,key) {
    const node = ast.statements.find(s => s.name?.text===key || s.declarationList?.declarations[0]?.name.text===key);
    assert.ok(node,key);
    return node;
  }
  const take=(ast,keys)=>keys.map(key=>named(ast,key).getText(ast)).join('\n');
  function methods(ast,owner,keys) {
    const klass=named(ast,owner);
    return keys.map(key => {
      const method=klass.members.find(m=>m.name?.text===key);
      assert.ok(method,key);
      return method.getText(ast).replace(/^@Remote\([^\n]+\)\s*/, '');
    }).join('\n');
  }
  const complete = ast => ast.statements.filter(s=>!ts.isImportDeclaration(s)&&!ts.isExportDeclaration(s))
    .map(s=>s.getText(ast)).join('\n');
  const source = [
    "import {randomUUID} from 'node:crypto';",
    complete(deque), complete(error), complete(remote),
    take(values,['hasIntrinsicConstructor','isIntrinsicObjectPrototype','hasPlainArrayPrototype','hasPlainObjectPrototype','hasPlainPrototype']),
    complete(json), take(protocol,['REMOTE_EVENT_STREAM_ENDPOINT','REMOTE_EVENT_STREAM_READY']),
    take(gateway,['TypertGatewayError','RemoteEventQueue','isObject','isPlainObject','assertPeerLive','requireInteractions',
      'remoteRequest','releaseUplink','assertRemoteEventName','assertRemoteEventFrame','assertExactArguments',
      'validateArguments','endpointOf','rpcFailure','rpcError']),
    'export {rpcError};',
    'export class Gateway {remoteEventClients=new Map(); pendingRemoteEvents=new Map();',
    methods(gateway,'TypertGatewayService',['openWireStream','openRemoteEvents','openStream','prepareInvocation',
      'resolveDescriptor','resolveSrcDescriptor','resolveReceiverContext','broadcastRemoteEvent','removeRemoteEventClient']),'}',
    // Seeded storage rows already conform to the workspace codecs.
    'const brandString=v=>v, workspaceDomainState={parse:v=>v}, workspaceRecord={parse:v=>v};',
    complete(feed), 'export class Controller {',
    methods(workspace,'WorkspaceController',['follow']),'}',
  ].join('\n');
  const result=ts.transpileModule(source,{reportDiagnostics:true,compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}});
  assert.equal(result.diagnostics.length,0);
  return result.outputText;
}

