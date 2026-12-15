import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import test from 'node:test';
import {fileURLToPath} from 'node:url';
import {hostStreamOracleModule} from './host-stream-oracle.mjs';

function peer() {
  const abort = new AbortController();
  return {abort,signal:abort.signal,interactions:'answer',principal:{kind:'owner'}};
}
const ownerContext = {
  typert:{local:{get:key=>key==='workspace/follow' ? {
    service:'workspaceController',namespace:'workspace',method:'follow',parameters:[],invocation:{kind:'direct'},mode:'stream',
  }:undefined,hasSeen:()=>false}},
  reflect:{props:{}},get:()=>undefined,
};
const emptyUplink = {async *[Symbol.asyncIterator]() {}};
const open = (gateway, endpoint, payload, owner) => gateway.openWireStream(endpoint,payload,emptyUplink,
  owner,owner.signal,new AbortController());
async function failure(api, operation) {
  try { await operation(); } catch (e) { return api.rpcError(e); }
  throw Error('Pinned stream unexpectedly accepted malformed call');
}

async function trace(api,input) {
  const gateway = new api.Gateway();
  gateway.ctx=ownerContext;
  const source={lifetime:new AbortController(),host:{home:input.home}};
  const failures=[];
  const owner=peer();
  for(const {endpoint,payload,source:mounted} of input.calls) {
    gateway.remoteEvents=mounted?source:undefined;
    failures.push(await failure(api,async()=>{
      const iter=await open(gateway,endpoint,payload,owner);
      return iter.next();
    }));
  }
  gateway.remoteEvents=source;
  const connection=async owner=>{
    const stream=await open(gateway,'$events',{args:{}},owner);
    const {clientId,...ready}=(await stream.next()).value;
    assert.match(clientId,/^[\da-f]{8}-[\da-f]{4}-4[\da-f]{3}-[89ab][\da-f]{3}-[\da-f]{12}$/i);
    return {stream,ready,clientId};
  };
  const firstOwner=peer(),secondOwner=peer();
  const a=await connection(firstOwner),b=await connection(secondOwner);
  const emit=(event,args)=>gateway.broadcastRemoteEvent({event,args});
  emit('commands/change',['session',{x:[1,true,null]}]);
  const events=[(await a.stream.next()).value,(await b.stream.next()).value];
  const close=a.stream.next();firstOwner.abort.abort();
  const closed=(await close).done;
  emit('settings/document-updated',[]);
  events.push((await b.stream.next()).value);
  let lossless;
  try { emit('commands/change',[-0]); } catch(e) { lossless=e.message; }
  assert.ok(lossless);

  const storage=input.storage;
  let rows=storage.global.workspaceIds.map(id=>({id,...storage.tables.workspaces[id]}));
  let changed;
  const ctx={on:(event,fn)=>{assert.equal(event,'domain/changed');changed=fn;},
    workspaceRegistry:{list:()=>rows,get:id=>rows.find(w=>w.id===id),archivedSessionIds:[],pinnedSessionIds:[]},
    remoteAccess:{allows:()=>true}};
  const controller=new api.Controller();
  controller.ctx=ctx; controller.feed=new api.WorkspaceFeed(ctx);
  const follower=controller.follow(owner.signal);
  const baseline=(await follower.next()).value;
  rows=rows.filter(row=>row.id!=='b');
  changed({domain:'workspace',table:'',operation:'put',value:{...storage.global,workspaceIds:rows.map(r=>r.id)}});
  changed({domain:'workspace',table:'workspaces',key:'b',operation:'deleted'});
  const workspace=[baseline,(await follower.next()).value,(await follower.next()).value];
  const wait=follower.next();
  owner.abort.abort();
  const reset=(await wait).done;
  secondOwner.abort.abort();
  await b.stream.return();
  const stale=await failure(api,()=>open(gateway,'$events',{args:{}},owner));
  const lastOwner=peer(), c=await connection(lastOwner);
  lastOwner.abort.abort();
  await c.stream.return();
  const retired=await failure(api,()=>open(gateway,'$events',{args:{}},lastOwner));
  assert.equal(gateway.remoteEventClients.size,0);
  return {failures,ready:[a.ready,b.ready,c.ready],distinct:new Set([a.clientId,b.clientId,c.clientId]).size===3,
    events,closed,lossless,workspace,reset,stale,retired};
}

test('Windows owner Gateway and native Host agree on stream frames, failures, release and replacement', {
  skip:process.platform!=='win32',timeout:180000,
},async()=>{
  const home='C:\\Users\\開発';
  const row=title=>({path:'C:\\Projects\\'+title,title,sessionIds:[],createdAt:'2026-01-01T00:00:00.000Z',updatedAt:'2026-01-01T00:00:00.000Z'});
  const storage={unit:{name:'workspace',version:2},global:{workspaceIds:['a','b'],initialized:true,archivedSessionIds:[],pinnedSessionIds:[]},
    tables:{workspaces:{a:row('First'),b:row('Second')}}};
  const calls=[
    ['$events',null],['$events',{}],['$events',{args:[]}],['$events',{args:{x:1}}],
    ['$events',{args:{},other:true}],['$events',{args:{}},false],['$events',{args:{x:1}},false],
    ['workspace/follow',null],['workspace/follow',{args:{a:1,2:0,'\ud800':false}}],['workspace/follow',{args:{}},true,false],
    ['invalid',{args:{}}],['no/such',{args:{}}],['invalid/remote/name',{}],
  ].map(([endpoint,payload,source=true,workspace=true])=>({endpoint,payload,source,workspace}));
  const input={home,storage,calls};
  const module='data:text/javascript;base64,'+Buffer.from(hostStreamOracleModule()).toString('base64');
  const originalTrace=await trace(await import(module),input);
  const result=spawnSync('cargo',['run','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','host_stream_parity'],{
    cwd:fileURLToPath(new URL('../',import.meta.url)),encoding:'utf8',input:JSON.stringify(input),timeout:120000,maxBuffer:4*1024*1024,
  });
  assert.equal(result.status,0,result.error?.message??result.stderr);
  assert.deepEqual(JSON.parse(result.stdout),originalTrace);
});

