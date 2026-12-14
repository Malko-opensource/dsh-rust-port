import assert from 'node:assert/strict';
import {runInNewContext} from 'node:vm';
import {evaluateDeclarations} from './reference-declarations.mjs';

export async function compareWorkspaceOrder(adapted, runNative) {
  const requests = [
    ['wrong','a'], ['w','unknown','\ud800'], ['w','a','invalid'], ['w','a','a'],
    ['w','b','orphan'], ['w','c','b'], ['w','c','b'], ['w','a'], ['w','b','a'], ['w','\udfff']
  ].map(([workspaceId,sessionId,beforeSessionId])=>({workspaceId,sessionId,beforeSessionId}));
  const {initial,results} = runNative(requests.map(r=>JSON.stringify(r)));
  const context = {initial};
  evaluateDeclarations(adapted, {
    'packages/util/brand/src/index.ts':['brandString'],
    'packages/util/error/src/index.ts':['HarnessError'],
    'packages/typert/protocol/src/remote-error.ts':['RemoteError'],
    'packages/workspace/workspace/src/entity.ts':['unchangedSentinel','WorkspaceMoveInvalidError','WorkspaceEntity'],
    'packages/api/workspace-controller/src/feed.ts':['workspaceView'],
    'packages/api/workspace-controller/src/commands.ts':['WorkspaceCommands','workspaceNotFound']
  },context);
  // Compare the original entity and command, supplying just its table, clock,
  // and membership index. Match the clock at each native successful write.
  const apply = runInNewContext(`(() => {
    let record = initial;
    const table = {update:async (_,fn) => (record=fn(record))};
    const entity = new WorkspaceEntity({table:()=>table, candidateMatches:id=>id!=='orphan'},'w',record);
    const command = new WorkspaceCommands({workspaceRegistry:{get:id=>id==='w'?entity:undefined}});
    return async (req, clock) => {
      globalThis.Date = class { toISOString() { return clock; } };
      try { return {value:await command.insertSessionBefore(req)}; }
      catch(e) { if (!(e instanceof RemoteError)) throw e; return {error:{code:e.code,message:e.message,details:e.details}}; }
    };
  })()`,context);
  assert.equal(results.length, requests.length);
  for (const [i,result] of results.entries()) {
    const actual = result.error === undefined ? {value:JSON.parse(result.value)} : {error:JSON.parse(result.error)};
    const expected = await apply(requests[i], actual.value?.workspace.updatedAt);
    assert.deepEqual(actual,JSON.parse(JSON.stringify(expected)), 'workspace order case ' + i);
  }
  return {cases:requests.length};
}
