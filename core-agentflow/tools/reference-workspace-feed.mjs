import assert from 'node:assert/strict';
import {runInNewContext} from 'node:vm';
import {z} from 'zod';
import {evaluateDeclarations} from './reference-declarations.mjs';

export async function compareWorkspaceFeed(adapted, cases) {
  let count=0;
  for (const {first,second,renamed,frames} of cases) {
    const rows=new Map();
    let order=[], publish, dispose;
    const ctx={
      workspaceRegistry:{
        archivedSessionIds:[],pinnedSessionIds:[],
        list:()=>order.map(id=>rows.get(id)), get:id=>rows.get(id)
      },
      on(event,handler){ assert.equal(event,'domain/changed'); publish=handler; },
      effect(register){ dispose=register(); }
    };
    const context={z,ctx};
    evaluateDeclarations(adapted,{
      'packages/util/brand/src/index.ts':['brandString'],
      'packages/util/deque/src/index.ts':['MIN_CAPACITY','Deque'],
      'packages/workspace/workspace/src/spec.ts':['workspaceId','sessionId','workspaceRecord','workspacePendingMutation','workspaceDomainState'],
      'packages/api/workspace-controller/src/feed.ts':['workspaceView','changedWorkspaceView','WorkspaceFeed','sameStrings','WorkspaceFollower']
    },context);
    const feed=runInNewContext('new WorkspaceFeed(ctx)',context);
    const lifetime=new AbortController();
    const stream=feed.follow(lifetime.signal);
    async function next(){
      const frame=await stream.next();
      assert.equal(frame.done,false,'original workspace stream ended before the expected frame');
      return frame.value;
    }
    const opening=await next();
    const actual=[opening];
    function save(view) {
      const {workspaceId,...record}=view;
      rows.set(workspaceId,{id:workspaceId,...record});
      publish({domain:'workspace',table:'workspaces',key:workspaceId,operation:'put',value:record});
    }
    function ordered(ids) {
      order=ids;
      publish({domain:'workspace',table:'',operation:'put',value:{initialized:true,workspaceIds:ids}});
    }
    const a=first.workspaceId,b=second.workspaceId;
    try {
      save(first); ordered([a]); save(second); ordered([b,a]);
      save(renamed); ordered([a,b]); ordered([a]);
      rows.delete(b); publish({domain:'workspace',table:'workspaces',operation:'deleted',key:b});
      // Drain every frame in order. A sentinel confirmed by the original follows
      // them, so missing or extra native frames cannot set the expected count.
      const stop={...renamed,title:'end of comparison'};
      save(stop);
      const timeout=setTimeout(()=>lifetime.abort(),5000);
      try {
        for (;;) {
          const value=await next();
          if (value.type==='upsert' && value.workspace.title===stop.title) break;
          actual.push(value);
        }
      } finally { clearTimeout(timeout); }
      assert.deepEqual(frames,JSON.parse(JSON.stringify(actual)));
      count+=actual.length;
    } finally { lifetime.abort(); await stream.return(); dispose(); }
  }
  return {backends:cases.length,frames:count};
}
