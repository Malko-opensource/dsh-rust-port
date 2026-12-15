import {expect, it, vi} from 'vitest';
import {createWorkspaceList, followWorkspaceList} from '../../app/src/workspace-list.js';

const {invoke} = vi.hoisted(() => ({invoke:vi.fn()}));
vi.mock('@tauri-apps/api/core', () => ({invoke,Channel:class {constructor(callback){this.onmessage=callback;}}}));

it('applies early increments after the baseline and releases a pending subscription on unmount', async () => {
  const registrations = [];
  invoke.mockImplementation((cmd,args) => cmd === 'follow_workspaces'
    ? new Promise(resolve => registrations.push({...args,resolve})) : Promise.resolve());
  const model=createWorkspaceList();
  const fail=vi.fn();
  const first=followWorkspaceList(model,fail), channel=registrations[0];
  const a={workspaceId:'a',title:'old',updatedAt:'2024-01-01T00:00:00Z'};
  const b={workspaceId:'b',title:'new',updatedAt:'2024-01-02T00:00:00Z'};
  const baseline=JSON.stringify({type:'baseline',value:{items:[a],archivedSessionIds:[],pinnedSessionIds:[]}});
  channel.frames.onmessage(JSON.stringify({type:'upsert',workspace:b}));
  channel.frames.onmessage(JSON.stringify({type:'order',workspaceIds:['a','b']}));
  channel.resolve(baseline);
  await first.ready;
  expect(model.getSnapshot().items).toEqual([a,b]);
  first.dispose();
  channel.frames.onmessage(JSON.stringify({type:'remove',workspaceId:'b'}));
  const next=followWorkspaceList(model,fail);
  next.dispose();
  registrations[1].resolve(baseline);
  await next.ready;
  expect(model.getSnapshot().items).toEqual([a,b]);
  expect(invoke.mock.calls.filter(([cmd])=>cmd==='unfollow_workspaces').map(([,args])=>args.subscription))
    .toEqual(registrations.map(({subscription})=>subscription));
  expect(fail).not.toHaveBeenCalled();
});

it('rolls back rejected native reorders and keeps a newer committed stream order', async () => {
  const model = createWorkspaceList();
  const rows = ['a', 'b', 'c'].map(workspaceId => ({workspaceId}));
  model.replaceBaseline({items: rows, archivedSessionIds: [], pinnedSessionIds: []});
  const ids = () => model.getSnapshot().items.map(row => row.workspaceId);
  let reject;
  invoke.mockImplementation(() => new Promise((_, fail) => { reject = fail; }));
  const first = model.insertBefore('a');
  expect(ids()).toEqual(['b', 'c', 'a']);
  reject(JSON.stringify({code:'workspace/not-found', message:'missing', details:{workspaceId:'a'}}));
  expect(await first).toMatchObject({ok:false, error:{isDSHRemoteError:true, code:'workspace/not-found'}});
  expect(ids()).toEqual(['a', 'b', 'c']);

  const second = model.insertBefore('c', 'a');
  model.replaceOrder(['b', 'a', 'c']);
  reject(new Error('disconnected'));
  expect(await second).toMatchObject({ok:false, error:{code:'gateway/internal'}});
  expect(ids()).toEqual(['b', 'a', 'c']);
});

it('publishes terminal stream failures on the shared model and recovers on a new baseline', async () => {
  const model = createWorkspaceList(), failed = vi.fn();
  invoke.mockRejectedValueOnce(JSON.stringify({code:'gateway/internal',message:'read failed',details:{}}));
  const first = followWorkspaceList(model, failed);
  await first.ready;
  expect(model.getSnapshot()).toMatchObject({state:'error', error:{code:'gateway/internal',message:'read failed'}});
  expect(failed).toHaveBeenCalledTimes(1);
  invoke.mockResolvedValueOnce(JSON.stringify({type:'baseline',value:{items:[],archivedSessionIds:[],pinnedSessionIds:[]}}));
  invoke.mockResolvedValueOnce(undefined);
  const second = followWorkspaceList(model, failed);
  await second.ready;
  expect(model.getSnapshot()).toMatchObject({phase:'ready',state:'idle',error:null});
  second.dispose();
});


it('closes a late workspace lookup registration after the caller has already cancelled', async () => {
  let register;
  const close=vi.fn();
  invoke.mockImplementation((cmd,args) => {
    if (cmd === 'begin_workspace_lookup') return new Promise(resolve => { register = resolve; });
    if (cmd === 'close_workspace_lookup') { close(args.lease); return Promise.resolve(); }
    throw Error(cmd);
  });
  const controller = new AbortController(), model = createWorkspaceList();
  const pending = model.initializeDefault(controller.signal);
  controller.abort();
  await expect(pending).resolves.toMatchObject({ok:false,error:{code:'gateway/cancelled'}});
  register('lookup-23');
  await vi.waitFor(() => expect(close).toHaveBeenCalledExactlyOnceWith('lookup-23'));
});

it('merges a default workspace response and leaves the model alone for an ineligible or cancelled lookup', async () => {
  const row = {workspaceId:'default',title:'default-workspace',updatedAt:'2024-01-01T00:00:00Z'};
  let answer = Promise.resolve(JSON.stringify({workspace:row})), notify;
  const close = vi.fn();
  invoke.mockImplementation(async (cmd,args) => {
    if (cmd === 'begin_workspace_lookup') return 'lookup-35';
    if (cmd === 'close_workspace_lookup') { close(args.lease); return; }
    if (cmd === 'initialize_default_workspace') { notify?.(); return await answer; }
    throw Error(cmd);
  });
  const model = createWorkspaceList();
  expect(await model.initializeDefault()).toEqual({ok:true,value:{workspace:row}});
  expect(model.getSnapshot().items).toEqual([row]);
  answer = Promise.resolve(null);
  expect(await model.initializeDefault()).toEqual({ok:true,value:undefined});
  let late;
  answer = new Promise(resolve => {late=resolve;});
  const started = new Promise(resolve => {notify=resolve;});
  const controller = new AbortController();
  const pending = model.initializeDefault(controller.signal);
  await started;
  controller.abort();
  await expect(pending).resolves.toMatchObject({ok:false,error:{code:'gateway/cancelled'}});
  late(JSON.stringify({workspace:{...row,workspaceId:'late'}}));
  await Promise.resolve();
  expect(model.getSnapshot().items).toEqual([row]);
  expect(close.mock.calls).toEqual([['lookup-35'],['lookup-35'],['lookup-35']]);
});

