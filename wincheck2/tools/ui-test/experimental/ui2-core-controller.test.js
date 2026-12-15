// ui2-core transcript on the Session controller (the original's architecture, ui-chat apply.ts:143, navigation.ts:365):
// with the real ClientSessions (app/src/session-controller/sessions/service.js) and the uiConversation service
// installed, SessionTranscript retains its Session with the conversation facet, takes durable records from the
// Session's event source, reads its Chat rows from uiConversation.binding(session).target('chat') (the Chat target
// ui-chat registers, transcript-reasoning/conversation-nodes.js), and pages older history through the Session. The
// Remote serves session/follow and session/page through the packaged desktop boundary (ui2-core-history.js), so this
// file needs the session-host encoder patches; the Workspace lease is opened only for the Turn outline, documents and
// images, never for history.
import {afterEach,expect,it} from 'vitest';
import {flushSync} from 'svelte';
import {readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {dirname,join} from 'node:path';
import {mountComponent} from '../mount.svelte.js';
import {Context} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {ClientSessions} from '../../../app/src/session-controller/sessions/service.js';
import {UiConversation} from '../../../app/src/composer/ui-conversation.js';
import {registerConversationNodes} from '../../../app/src/transcript-reasoning/conversation-nodes.js';
import Transcript from '../../../app/src/SessionTranscript.svelte';
import {createConversationSession} from '../../../app/src/composer/conversation-session.js';
import {at,completedTurn,serveHistory,serveRemoteHistory} from './ui2-core-history.js';

const RECORDED=JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)),'fixtures','assistant_stream.json'),'utf8'));
const cleanups=[];
afterEach(async()=>{localStorage.clear();for(const cleanup of cleanups.splice(0).reverse()) await cleanup();document.body.replaceChildren();});
const tick=async(n=10)=>{for(let i=0;i<n;i++){await new Promise(r=>setTimeout(r));flushSync();}};
function idleStream() {
  let end;
  const ended=new Promise(resolve=>{end=resolve;});
  return {signal:new AbortController().signal,restart(){},async *[Symbol.asyncIterator](){await ended;},dispose:async()=>{end();}};
}

async function controllerBench({history,lease={},conversation}) {
  const served=serveRemoteHistory(history);
  const ipc=await serveHistory({s1:{workspace:'w',records:[],...lease}});
  cleanups.push(ipc.cleanup);
  const ctx=new Context();
  const summary={sessionId:'s1',title:'T',cwd:'/work',running:false,blank:false,updatedAt:1,formatStatus:'current'};
  const remote={$mount:async()=>async()=>{},$on:()=>()=>{},
    $stream:options=>options.name==='session event stream' ? served.stream(options) : idleStream(),
    session:{list:async()=>({ok:true,value:{items:[summary]}}),follow:(request,signal)=>served.follow(request,signal),
      page:request=>served.page(request),projections:async()=>({ok:false,error:{code:'x',message:'unused',details:{}}}),
      prompt:async()=>({ok:true,value:{accepted:true}}),cancel:async()=>({ok:true})},
    subagents:{prompt:async()=>({ok:true,value:{}}),interruptByUser:async()=>({ok:true})},
    commands:{execute:async()=>({ok:true})}};
  ctx.provide('remote',remote);
  const sessions=new ClientSessions(ctx,remote);
  await sessions.refresh();
  // As composer/plugin.js and transcript-reasoning/plugin.js install them.
  ctx.inject(['sessions'],scope=>{new UiConversation(scope,scope.get('sessions'));});
  ctx.inject(['uiConversation'],scope=>registerConversationNodes(scope));
  await tick();
  cleanups.push(async()=>{await ctx.fiber.dispose?.();});
  const target=document.body.appendChild(document.createElement('div'));
  const view=mountComponent(Transcript,target,{commandContext:ctx,workspaceId:'w',sessionId:'s1',directory:'/work',title:'T',
    language:'en',base:{close:'Close',retry:'Retry',cancel:'Cancel'},onClose(){},...conversation?{conversation}:{}});
  cleanups.push(()=>view.destroy());
  return {ctx,sessions,served,ipc,target};
}

it('retains the Session with the conversation facet and reads its Chat rows from the public Chat target, not the lease history',async()=>{
  const records=completedTurn(1,1,{prompt:'Controller question',reply:'Controller answer'});
  const b=await controllerBench({history:{s1:{records}}});
  await expect.poll(()=>b.target.textContent).toContain('Controller answer');
  expect(b.target.textContent).toContain('Controller question');
  // Retained by the transcript as the main view (navigation.ts:365) with the conversation facet.
  expect(b.sessions.retainInfo('s1').getSnapshot()).toMatchObject({referenceCount:1,retainedBy:{mainView:1}});
  // The Session controller followed the ordinary address; the lease opened only for the Workspace's own facts.
  expect(b.served.follows.map(request=>request.address)).toEqual([{kind:'session',sessionId:'s1'}]);
  expect(b.ipc.opens).toEqual([{workspaceId:'w',sessionId:'s1'}]);
  // The rows the transcript renders are the public binding's Chat target.
  const chat=b.ctx.get('uiConversation').binding('s1').target('chat').getSnapshot();
  expect(chat.nodes.values().filter(node=>node.kind==='user').map(node=>node.anchorSeq)).toEqual([2]);
});

it('folds the recorded assistant stream through the Session into the Chat target\'s running step',async()=>{
  const records=[...completedTurn(1,1),at(7,'turn/start',{turn:2}),at(8,'step/start',{turn:2,step:1})];
  const baseline={...RECORDED.opening,activeAttempt:{...RECORDED.opening.activeAttempt,startedAfterSeq:8,turn:2,step:1}};
  const frames=RECORDED.frames.slice(0,1);
  const b=await controllerBench({history:{s1:{records,baseline,frames}}});
  const chat=()=>b.ctx.get('uiConversation').binding('s1').target('chat').getSnapshot();
  const running=()=>chat()?.nodes.values().find(node=>node.kind==='assistant-step'&&node.data.status==='running');
  await expect.poll(()=>running()?.data.blocks.length).toBe(3);
  expect(b.target.textContent).toContain('hello back');
  expect(running().anchorSeq).toBe(8 + 1 - 1 / 3);
});

it('pages older history through the Session (session/page by its address), prepending durable records',async()=>{
  const older=completedTurn(1,1,{prompt:'Older question',reply:'Older answer'});
  const records=completedTurn(2,7,{prompt:'Newer question',reply:'Newer answer'});
  const b=await controllerBench({history:{s1:{records,older}}});
  await expect.poll(()=>b.target.textContent).toContain('Newer answer');
  expect(b.target.textContent).not.toContain('Older answer');
  await b.sessions.binding('s1').session.loadOlder();
  await expect.poll(()=>b.target.textContent).toContain('Older answer');
  expect(b.served.pages.map(request=>request.address)).toEqual([{kind:'session',sessionId:'s1'}]);
});

it('stops paging on a failed or non-advancing older page and offers the original\'s retry at the history edge',async()=>{
  const older=completedTurn(1,1,{prompt:'Older question',reply:'Older answer'});
  const records=completedTurn(2,7,{prompt:'Newer question',reply:'Newer answer'});
  const b=await controllerBench({history:{s1:{records,older,failPages:['error','stale']}}});
  await expect.poll(()=>b.target.textContent).toContain('Newer answer');
  const edge=()=>b.target.querySelector('button[data-chat-history]');
  // A Host failure: the window does not move, the Session records the failure, and the edge becomes the retry
  // control (ChatView.tsx:260-271 'chat.retryOlder') instead of a loop of further requests.
  edge().click();
  await expect.poll(()=>edge()?.textContent).toBe('Retry loading');
  expect(edge().dataset.chatHistory).toBe('error');
  expect(b.served.pages).toHaveLength(1);
  expect(b.target.textContent).not.toContain('Older answer');
  // A page that does not reach before the window is the same failure (sessions/session.ts prepareOlder).
  edge().click();
  await tick();
  expect(b.served.pages).toHaveLength(2);
  expect(edge().textContent).toBe('Retry loading');
  // The retry that succeeds prepends the page and leaves the history start.
  edge().click();
  await expect.poll(()=>b.target.textContent).toContain('Older answer');
  expect(b.served.pages).toHaveLength(3);
  expect(edge()).toBeNull();
  expect(b.target.textContent).toContain('Start of conversation');
});

it('a running step\'s math fence streams as its source, and renders as display math once the step settles (AssistantNodeView.tsx:54)',async()=>{
  const text='Formula:\n```math\nx^2\n```';
  const records=[...completedTurn(1,1),at(7,'turn/start',{turn:2}),at(8,'step/start',{turn:2,step:1})];
  const baseline={revision:3,activeAttempt:{attemptId:'m1',startedAfterSeq:8,turn:2,step:1,nextIndex:2,stream:[
    {type:'chunk',time:100,chunk:{type:'block-start',index:0,blockType:'text'}},
    {type:'text-chunks',time0:101,index:0,dt:[],texts:[text]}]}};
  const math=target=>target.querySelector('.katex, math');
  // Running: the open step's text streams, so the fence shows its source.
  const running=await controllerBench({history:{s1:{records,baseline}}});
  await expect.poll(()=>running.target.textContent).toContain('x^2');
  expect(math(running.target)).toBeNull();
  for(const cleanup of cleanups.splice(0).reverse()) await cleanup();
  document.body.replaceChildren();
  // Settled: the committed message renders the fence as display math.
  const settled=at(9,'assistant/message',{turn:2,step:1,stream:[],message:{role:'assistant',id:'m1',
    source:{kind:'model',provider:'fixture',model:'model'},content:[{type:'text',text}]}},{surfaceOp:'append'});
  const frames=[{type:'assistant-stream',frame:{type:'end',attemptId:'m1',revision:4,index:2,
    outcome:{kind:'committed',eventType:'assistant/message',seq:9}}},settled];
  const done=await controllerBench({history:{s1:{records,baseline,frames}}});
  await expect.poll(()=>math(done.target)).toBeTruthy();
});

it('request inspection reports a failed older page instead of "not recorded" (RequestInspection error)',async()=>{
  const older=completedTurn(1,1,{prompt:'Older question',reply:'Older answer'});
  const records=completedTurn(2,7,{prompt:'Newer question',reply:'Newer answer'});
  const conversation=createConversationSession({sessionId:'s1'});
  const b=await controllerBench({history:{s1:{records,older,failPages:['error']}},conversation});
  await expect.poll(()=>b.target.textContent).toContain('Newer answer');
  await expect.poll(()=>typeof conversation.inspectRequest.getSnapshot()).toBe('function');
  // Turn 1's request lies in the older page, which fails.
  flushSync(()=>conversation.inspectRequest.getSnapshot()(1,1));
  await expect.poll(()=>document.querySelector('[role="dialog"] [role="alert"]')?.textContent).toBe('Failed to load history');
  expect(document.body.textContent).not.toContain('not recorded');
  expect(b.served.pages).toHaveLength(1);
});

it('an inspection keeps its page failure when an unrelated durable append updates the trajectory meanwhile',async()=>{
  const older=completedTurn(1,1,{prompt:'Older question',reply:'Older answer'});
  const records=completedTurn(2,7,{prompt:'Newer question',reply:'Newer answer'});
  let release;
  const gate=new Promise(resolve=>{release=resolve;});
  const frames=[{wait:gate},...completedTurn(3,13,{prompt:'Third question',reply:'Third answer'})];
  const conversation=createConversationSession({sessionId:'s1'});
  const b=await controllerBench({history:{s1:{records,older,frames,failPages:['error']}},conversation});
  await expect.poll(()=>b.target.textContent).toContain('Newer answer');
  await expect.poll(()=>typeof conversation.inspectRequest.getSnapshot()).toBe('function');
  flushSync(()=>conversation.inspectRequest.getSnapshot()(1,1));
  const alert=()=>document.querySelector('[role="dialog"] [role="alert"]')?.textContent;
  await expect.poll(alert).toBe('Failed to load history');
  // The live append arrives while the dialog stays open: the requested history is still missing.
  release();
  await expect.poll(()=>b.target.textContent).toContain('Third answer');
  await tick();
  expect(alert()).toBe('Failed to load history');
  expect(document.body.textContent).not.toContain('not recorded');
});
