// ui2-core desktop path: the opened Session in the desktop workspace view (app/src/composer/OpenedSession.svelte,
// rendered by WorkspaceSessions.svelte) on a command context with no `sessions` service and no Session scope adapter,
// as the desktop shell runs today. With the ui-conversation half installed and 'main' declared (the layout root,
// shell-views/layout-plugin.js:52), the content renders through ConversationHost over the explicit Session binding;
// a plugin entry in an InputBar seat lands in the real composer; the binding's `access` hook answers through the
// remoteAccess service (false without it). Without the plugin or the 'main' declaration, the transcript, queue dock
// and composer render directly. The composer is mounted once either way. Desktop IPC is the Tauri mock.
import {afterEach,expect,it} from 'vitest';
import {flushSync} from 'svelte';
import {get} from 'svelte/store';
import {mountComponent} from '../mount.svelte.js';
import {Context} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {installProductLocale} from '../../../app/src/product-locale.js';
import {createDraftPool} from '../../../app/src/composer/draft-pool.js';
import {conversationSession,viewDefinitions} from '../../../app/src/composer/conversation-session.js';
import {trajectoryViewDefinition} from '../../../app/src/client-modules/packages/client/ui-trajectory/src/client/trajectory-snapshot-builder.js';
import * as conversation from '../../../app/src/composer/plugin.js';
import * as chat from '../../../app/src/transcript-reasoning/plugin.js';
import * as readAloud from '../../../app/src/experimental/client-ui-read-aloud/register.js';
import OpenedSession from '../../../app/src/composer/OpenedSession.svelte';
import Probe from './ui2-core-probe.svelte';
import NodeProbe from './ui2-core-node-probe.svelte';
import {readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {dirname,join} from 'node:path';
import {at,completedTurn,serveHistory,serveRemoteHistory} from './ui2-core-history.js';

// Assistant stream frames the Session host recorded (fixtures/assistant_stream.json, a copy of the session host's
// testdata/assistant_stream.json: the opening baseline after six frames and the later wire frames), as session/follow
// carries them.
const RECORDED=JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)),'fixtures','assistant_stream.json'),'utf8'));

const cleanups=[];
afterEach(async()=>{for(const cleanup of cleanups.splice(0).reverse()) await cleanup();document.body.replaceChildren();});
const tick=async(n=10)=>{for(let i=0;i<n;i++){await new Promise(r=>setTimeout(r));flushSync();}};
function idleStream() {
  let end;
  const ended=new Promise(resolve=>{end=resolve;});
  return {async *[Symbol.asyncIterator](){await ended;},dispose:async()=>{end();}};
}
/** The read-aloud status stream reports synthesis ready once; other streams stay idle. */
function streamFor(options) {
  if(options.name!=='Read-aloud status') return idleStream();
  let end;
  const ended=new Promise(resolve=>{end=resolve;});
  return {async *[Symbol.asyncIterator](){yield {value:{state:'ready'},accept(){}};await ended;},dispose:async()=>{end();}};
}
function install(ctx,module) {
  return ctx.plugin({name:module.name,inject:module.inject,apply(scope){
    scope.fiber.entry={options:{name:module.name+'/client'}};
    return module.apply(scope);
  }});
}

async function desktop({plugin=true,main=true,plugins=[],access,records=[],extra,prompt=()=>new Promise(()=>{}),output,remoteHistory}={}) {
  cleanups.push((await serveHistory({s1:{workspace:'w',records,output}})).cleanup);
  const ctx=new Context();
  const readAloudRemote={follow:()=>idleStream(),plan:async()=>({ok:true,value:[]}),synthesize:()=>idleStream(),sample:()=>idleStream(),
    configure:async()=>({ok:true})};
  // With `remoteHistory` the Remote serves session/follow and session/page through the packaged boundary (the Session
  // host routes); without it the desktop reads history through its lease only.
  const remoteSessions=remoteHistory===undefined ? undefined : serveRemoteHistory(remoteHistory);
  ctx.provide('remote',{$mount:async()=>async()=>{},$on:()=>()=>{},
    $stream:options=>remoteSessions!==undefined&&options.name==='session event stream' ? remoteSessions.stream(options) : streamFor(options),
    readAloud:readAloudRemote,
    session:{modelCatalog:()=>new Promise(()=>{}),selectModel:async()=>({ok:true}),prompt,cancel:async()=>{},
      ...remoteSessions===undefined ? {} : {follow:(request,signal)=>remoteSessions.follow(request,signal),page:request=>remoteSessions.page(request)}}});
  ctx.provide('remote.readAloud',readAloudRemote);
  const accessCalls=[];
  extra?.(ctx);
  if(access!==undefined) ctx.provide('remoteAccess',{source:(kind,id,action)=>{
    accessCalls.push([kind,id,action]);
    return {getSnapshot:()=>access==='grant',subscribe:()=>()=>{}};
  }});
  const slots=new SlotRegistry(ctx);
  const locale=installProductLocale(ctx,{languages:['en']});
  slots.installLocale(locale);
  // The layout root's 'main' declaration (shell-views/layout-plugin.js:52); the probe never renders.
  const root=main ? slots.register({name:'root',children:{main:{kind:'keyed',scope:'root'}}},Probe) : undefined;
  if(plugin) {
    await install(ctx,conversation).await?.();
    ctx.plugin({name:'probe',inject:['slots'],apply(scope){
      scope.fiber.entry={options:{name:'probe/client'}};
      scope.slots.inject('conversation.input.left',()=>scope.slots.register({name:'conversation.input.left',id:'probe-left',
        inject:()=>({label:'probe-left',keys:['sessionId']})},Probe));
    }});
  }
  for(const module of plugins) await install(ctx,module).await?.();
  await tick();
  const drafts=createDraftPool({uploads:()=>undefined,prompt,cancel:async()=>{}});
  cleanups.push(()=>drafts.dispose());
  const target=document.body.appendChild(document.createElement('div'));
  const view=mountComponent(OpenedSession,target,{useContextMenu:()=>()=>{},commandContext:ctx,workspaceId:'w',sessionId:'s1',
    directory:'/work',title:'Session',language:'en',base:{close:'Close',retry:'Retry',cancel:'Cancel'},draft:drafts.forSession('s1'),onClose(){}});
  cleanups.push(()=>view.destroy());
  await tick(20);
  return {ctx,slots,target,root,accessCalls,remoteSessions};
}
const composers=()=>document.querySelectorAll('[data-composer-card]').length;

it('renders through the conversation.content host without a sessions service; an InputBar entry lands in the composer',async()=>{
  const d=await desktop();
  expect(d.ctx.get('sessions')).toBeUndefined();
  expect(d.slots.hostFace().scope('session')).toBeUndefined();
  const factory=d.target.querySelector('[data-slot-factory="conversation.content"]');
  expect(factory.getAttribute('data-plugin')).toBe(conversation.name);
  const content=factory.querySelector('[data-conversation-content]');
  expect(content.getAttribute('data-conversation-session')).toBe('s1');
  // The composer is the conversation.composer.bar entry and is mounted once.
  expect(composers()).toBe(1);
  expect(document.querySelectorAll('textarea').length).toBe(1);
  const card=document.querySelector('[data-composer-card]');
  expect(card.closest('[data-slot="conversation.composer.bar"]')).toBeTruthy();
  const left=card.querySelector('[data-slot="conversation.input.left"]');
  expect(left.querySelector(':scope > [data-plugin="probe"][data-slot-item] > [data-entry="probe-left"]').getAttribute('data-owner'))
    .toBe('{"sessionId":"s1"}');
  // The transcript is the conversation.session entry; the queue is the dock's 'queue' entry over the same shared object.
  expect(content.querySelector('[data-slot="conversation.session"]')).toBeTruthy();
  const shared=conversationSession('s1');
  flushSync(()=>shared.setQueue([{id:'m1',source:{kind:'user'},content:[{type:'text',text:'queued words'}]}]));
  await tick();
  const dock=content.querySelector('[data-slot="conversation.input.dock"] [data-queue-dock]');
  expect(dock.textContent).toContain('queued words');
  expect(document.querySelectorAll('[data-queue-dock]').length).toBe(1);
  // Typing goes to the Session's draft, which the shared input face reports.
  const textarea=card.querySelector('textarea');
  flushSync(()=>{textarea.value='hello';textarea.dispatchEvent(new Event('input',{bubbles:true}));});
  await tick();
  expect(shared.input.getSnapshot().draft).toBe('hello');
});

it('keeps the direct transcript, queue dock and composer when the conversation plugin is not registered',async()=>{
  const d=await desktop({plugin:false});
  expect(d.target.querySelector('[data-slot-factory]')).toBeNull();
  expect(composers()).toBe(1);
  expect(document.querySelectorAll('textarea').length).toBe(1);
  expect(document.querySelector('[data-composer-overlay]')).toBeNull();
  const shared=conversationSession('s1');
  flushSync(()=>shared.setQueue([{id:'m1',source:{kind:'user'},content:[{type:'text',text:'queued words'}]}]));
  await tick();
  expect(document.querySelectorAll('[data-queue-dock]').length).toBe(1);
});

it('installs the content group with the main declaration and withdraws it with that declaration',async()=>{
  const none=await desktop({main:false});
  expect(none.target.querySelector('[data-slot-factory]')).toBeNull();
  expect(none.slots.hostFace().factoryOf('conversation.content')).toBeUndefined();
  expect(composers()).toBe(1);
  for(const cleanup of cleanups.splice(0).reverse()) await cleanup();
  document.body.replaceChildren();
  const d=await desktop();
  expect(d.target.querySelector('[data-slot-factory="conversation.content"]')).toBeTruthy();
  // The layout root goes away: the Factory and its entries leave, and the Session falls back to the direct composer.
  d.root();
  await tick(20);
  expect(d.slots.hostFace().factoryOf('conversation.content')).toBeUndefined();
  expect(d.target.querySelector('[data-slot-factory]')).toBeNull();
  expect(composers()).toBe(1);
  expect(d.target.querySelector('[data-composer-overlay]')).toBeNull();
});

const READ=/Read aloud|朗读/;
async function readAloudTail(access) {
  const d=await desktop({plugins:[chat,readAloud],access,records:completedTurn(1,1)});
  await expect.poll(()=>d.target.querySelector('[data-turn-tail="1"]')).toBeTruthy();
  await tick(10);
  const tail=d.target.querySelector('[data-turn-tail="1"]');
  const actions=[...tail.querySelectorAll('[data-slot="conversation.chat.assistant-actions"] [data-plugin="'+readAloud.name+'"]')];
  return {d,tail,actions};
}

it('answers the read-aloud access through the remoteAccess service on the desktop binding: granted',async()=>{
  const {d,actions}=await readAloudTail('grant');
  expect(actions.length).toBe(1);
  expect(actions[0].querySelector('button')).toBeTruthy();
  expect(d.accessCalls).toContainEqual(['session','s1','readAloud/synthesize']);
});

it('answers the read-aloud access through the remoteAccess service on the desktop binding: denied; absent, the owner is allowed',async()=>{
  const denied=await readAloudTail('deny');
  expect(denied.actions.length).toBe(1);
  expect(denied.actions[0].querySelector('button')).toBeNull();
  expect(denied.d.accessCalls).toContainEqual(['session','s1','readAloud/synthesize']);
  for(const cleanup of cleanups.splice(0).reverse()) await cleanup();
  document.body.replaceChildren();
  // Without the service the desktop Peer is the local Host's owner, whom remoteAccess allows (remote-access/mount.js
  // `source`): the binding and the direct composer read the same answer.
  const absent=await readAloudTail(undefined);
  expect(absent.actions.length).toBe(1);
  expect(absent.actions[0].querySelector('button')).toBeTruthy();
});

it('dispatches each consecutive assistant image group through the declared conversation.chat.message.images slot',async()=>{
  const image=name=>({type:'image',attachment:{id:name,name,mediaType:'image/png'}});
  const imagesProbe={name:'images-probe',inject:['slots'],apply(scope){
    scope.fiber.entry={options:{name:'images-probe/client'}};
    scope.slots.inject('conversation.chat.message.images',()=>scope.slots.register({name:'conversation.chat.message.images',
      priority:200,inject:()=>({label:'images',keys:['images','align']})},Probe));
  }};
  const d=await desktop({plugins:[chat,imagesProbe],records:completedTurn(1,1,{content:[image('one.png'),image('two.png'),
    {type:'text',text:'Between'},image('three.png')]})});
  await expect.poll(()=>d.target.querySelectorAll('[data-entry="images"]').length).toBe(2);
  const groups=[...d.target.querySelectorAll('[data-slot="conversation.chat.message.images"] [data-entry="images"]')]
    .map(entry=>JSON.parse(entry.getAttribute('data-owner')));
  expect(groups).toEqual([
    {images:[{attachment:image('one.png').attachment},{attachment:image('two.png').attachment}],align:'start'},
    {images:[{attachment:image('three.png').attachment}],align:'start'}]);
  expect(d.target.textContent).toContain('Between');
});

it('branches a completed Turn at its turn/end seq when the Session access allows it, then opens the child',async()=>{
  const forks=[],opened=[];
  const uiWorkspace={forkSession:async(sessionId,onCreated,options)=>{forks.push([sessionId,options]);onCreated('child-9');return 'child-9';},
    openSession:id=>{opened.push(id);}};
  const d=await desktop({plugins:[chat],access:'grant',records:completedTurn(1,1),extra:ctx=>ctx.provide('uiWorkspace',uiWorkspace)});
  await expect.poll(()=>d.target.querySelector('[data-turn-tail="1"]')).toBeTruthy();
  const branch=d.target.querySelector('[data-turn-tail="1"] button[aria-label="Branch into a new conversation"]');
  expect(branch).toBeTruthy();
  flushSync(()=>branch.click());
  await tick();
  expect(forks).toEqual([['s1',{atSeq:6}]]);
  expect(opened).toEqual(['child-9']);
  expect(d.accessCalls).toContainEqual(['session','s1','session/fork']);
});

it('keeps the branch absent when the Session access denies forking',async()=>{
  const uiWorkspace={forkSession:async()=>'child-9',openSession(){}};
  const d=await desktop({plugins:[chat],access:'deny',records:completedTurn(1,1),extra:ctx=>ctx.provide('uiWorkspace',uiWorkspace)});
  await expect.poll(()=>d.target.querySelector('[data-turn-tail="1"]')).toBeTruthy();
  expect(d.target.querySelector('[data-turn-tail="1"] button[aria-label="Branch into a new conversation"]')).toBeNull();
});

it('openView routes inspection focus to the transcript\'s trajectory tab and ignores focus a transcript tab does not take',async()=>{
  const d=await desktop({plugins:[chat],records:completedTurn(1,1)});
  await expect.poll(()=>d.target.querySelector('[data-turn-tail="1"]')).toBeTruthy();
  const shared=conversationSession('s1');
  const selected=()=>d.target.querySelector('[role="tab"][aria-selected="true"]')?.textContent;
  expect(selected()).toBe('Chat');
  // The transcript's trajectory tab is the inspection target while it exists.
  expect(typeof shared.inspectCall.getSnapshot()).toBe('function');
  expect(typeof shared.inspectRequest.getSnapshot()).toBe('function');
  flushSync(()=>shared.openView('chat',{kind:'tool-call',callId:'call-1'}));
  await tick();
  expect(selected()).toBe('Chat');
  flushSync(()=>shared.openView('trajectory',{kind:'no-such-kind'}));
  await tick();
  expect(selected()).toBe('Chat');
  flushSync(()=>shared.openView('trajectory',{kind:'tool-call',callId:'call-1'}));
  await tick();
  expect(selected()).toBe('Trajectory');
});

it('a queued submission shows its local echo in the queue dock once the Host accepts it, until its queue row arrives',async()=>{
  const requests=[];
  const d=await desktop({prompt:async request=>{requests.push(request);return {ok:true,value:{accepted:true}};}});
  const shared=conversationSession('s1');
  flushSync(()=>shared.setRunning(true));
  const textarea=document.querySelector('[data-composer-card] textarea');
  flushSync(()=>{textarea.value='queued while running';textarea.dispatchEvent(new Event('input',{bubbles:true}));});
  flushSync(()=>textarea.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true,cancelable:true})));
  await tick();
  expect(requests.length).toBe(1);
  expect(shared.session.getSnapshot().pendingSubmissions).toMatchObject([{requestId:requests[0].requestId,placement:'queued',
    text:'queued while running',attachments:[]}]);
  const dock=()=>document.querySelector('[data-queue-dock]');
  await expect.poll(()=>dock()?.textContent ?? '').toContain('queued while running');
  // The Host's queue row carrying the request id takes the echo's place.
  flushSync(()=>shared.setQueue([{id:'q1',source:{kind:'user',rpcId:requests[0].requestId},content:[{type:'text',text:'queued while running'}]}]));
  await tick();
  expect(shared.session.getSnapshot().pendingSubmissions).toEqual([]);
  expect(dock().textContent.split('queued while running').length-1).toBe(1);
});

it('a queue row carrying the request id accepts the submission before its receipt; a receipt failing afterwards changes nothing (service.ts:310-313)',async()=>{
  const requests=[];
  let fail;
  const d=await desktop({prompt:request=>{requests.push(request);return new Promise(resolve=>{fail=()=>resolve({ok:false,
    error:{code:'session/prompt-failed',message:'receipt lost'}});});}});
  const shared=conversationSession('s1');
  flushSync(()=>shared.setRunning(true));
  const textarea=document.querySelector('[data-composer-card] textarea');
  flushSync(()=>{textarea.value='accepted by the inbox';textarea.dispatchEvent(new Event('input',{bubbles:true}));});
  flushSync(()=>textarea.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true,cancelable:true})));
  await tick();
  expect(requests.length).toBe(1);
  // The Host's queue row arrives before the receipt: the Host holds the message, so the draft is cleared.
  flushSync(()=>shared.setQueue([{id:'q1',source:{kind:'user',rpcId:requests[0].requestId},content:[{type:'text',text:'accepted by the inbox'}]}]));
  await expect.poll(()=>textarea.value).toBe('');
  expect(get(shared.draft)).toMatchObject({text:'',sending:false,error:'',failure:null});
  // The receipt then fails: nothing changes, no error, no restored draft, no echo.
  fail();
  await tick();
  expect(get(shared.draft)).toMatchObject({text:'',sending:false,error:'',failure:null});
  expect(shared.session.getSnapshot().pendingSubmissions).toEqual([]);
  expect(d.target.querySelector('[role="alert"]')).toBeNull();
});

it('an idle submission is a transcript echo, retired when the transcript reads its durable message; a rejected one never shows',async()=>{
  const requests=[];
  let reject=false;
  const d=await desktop({prompt:async request=>{requests.push(request);
    return reject ? {ok:false,error:{code:'x',message:'rejected'}} : {ok:true,value:{accepted:true}};}});
  const shared=conversationSession('s1');
  const textarea=document.querySelector('[data-composer-card] textarea');
  const send=text=>{
    flushSync(()=>{textarea.value=text;textarea.dispatchEvent(new Event('input',{bubbles:true}));});
    flushSync(()=>textarea.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true,cancelable:true})));
  };
  send('idle prompt');
  await tick();
  expect(shared.session.getSnapshot().pendingSubmissions).toMatchObject([{placement:'transcript',text:'idle prompt'}]);
  flushSync(()=>shared.retireSubmissions(new Set([requests[0].requestId])));
  expect(shared.session.getSnapshot().pendingSubmissions).toEqual([]);
  reject=true;
  send('rejected prompt');
  await tick();
  expect(shared.session.getSnapshot().pendingSubmissions).toEqual([]);
});

it('Chat shows idle and steering echoes as user bubbles; the queue row retires only a queued echo; a retry with the same request id echoes again',async()=>{
  const requests=[];
  let answer={ok:true,value:{accepted:true}};
  const d=await desktop({prompt:async request=>{requests.push(request);return answer;}});
  const shared=conversationSession('s1');
  const textarea=document.querySelector('[data-composer-card] textarea');
  const send=(text,key={})=>{
    flushSync(()=>{textarea.value=text;textarea.dispatchEvent(new Event('input',{bubbles:true}));});
    flushSync(()=>textarea.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true,cancelable:true,...key})));
  };
  const echoRows=()=>[...d.target.querySelectorAll('[data-submission-echo]')].filter(row=>row.tagName==='ARTICLE')
    .map(row=>[row.getAttribute('data-submission-echo'),row.textContent.includes('idle prompt')?'idle':row.textContent.includes('steer now')?'steer':'?']);
  send('idle prompt');
  await tick();
  await expect.poll(echoRows).toEqual([['transcript','idle']]);
  // An Inbox row naming the Chat echo's request id does not retire it; its durable message does.
  flushSync(()=>shared.setQueue([{id:'q0',source:{kind:'user',rpcId:requests[0].requestId},content:[{type:'text',text:'idle prompt'}]}]));
  expect(shared.session.getSnapshot().pendingSubmissions.map(echo=>echo.placement)).toEqual(['transcript']);
  flushSync(()=>shared.setQueue([]));
  flushSync(()=>shared.retireSubmissions([requests[0].requestId]));
  await tick();
  expect(echoRows()).toEqual([]);
  // While running, the accelerated gesture steers: the echo follows the running assistant, marked pending.
  flushSync(()=>shared.setRunning(true));
  send('steer now',{ctrlKey:true});
  await tick();
  await expect.poll(echoRows).toEqual([['steering','steer']]);
  expect(d.target.querySelector('article[data-submission-echo="steering"]').hasAttribute('data-pending')).toBe(true);
  flushSync(()=>shared.retireSubmissions([requests[1].requestId]));
  flushSync(()=>shared.setRunning(false));
  // A failed prompt leaves no echo; resending the unchanged draft reuses its request id and echoes once accepted.
  answer={ok:false,error:{code:'x',message:'nope'}};
  send('again');
  await tick();
  expect(shared.session.getSnapshot().pendingSubmissions).toEqual([]);
  answer={ok:true,value:{accepted:true}};
  flushSync(()=>textarea.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true,cancelable:true})));
  await tick();
  expect(requests.at(-1).requestId).toBe(requests.at(-2).requestId);
  expect(shared.session.getSnapshot().pendingSubmissions.map(echo=>echo.text)).toEqual(['again']);
});

it('the plan projection reaches the bar through the bound Session controller, and the direct fallback reads access, queue and plan',async()=>{
  const {en}=await import('../../../app/src/ported/packages/client/ui-conversation/src/client/locales.ts');
  const plan={getSnapshot:()=>({active:true}),subscribe:()=>()=>{}};
  const absent={getSnapshot:()=>undefined,subscribe:()=>()=>{}};
  const controller={getSnapshot:()=>({subagent:null,removed:false}),subscribe:()=>()=>{},
    projections:{faceOf:key=>key==='plan'?plan:absent}};
  const sessions=ctx=>ctx.provide('sessions',{binding:id=>id==='s1'?{session:controller}:undefined});
  const d=await desktop({extra:sessions});
  const placeholder=()=>document.querySelector('[data-composer-card] textarea').getAttribute('placeholder');
  expect(conversationSession('s1').projection('plan').getSnapshot()).toEqual({active:true});
  expect(placeholder()).toBe(en['placeholder.plan']);
  d.target.remove();
  for(const cleanup of cleanups.splice(0).reverse()) await cleanup();
  // The direct surface (no slots host): a denied cancel withdraws Stop; the queue picks the steer hint over plan.
  const direct=await desktop({plugin:false,main:false,access:'deny',extra:sessions});
  const shared=conversationSession('s1');
  flushSync(()=>{shared.setRunning(true);shared.setQueue([{id:'q',source:{kind:'user'},content:[{type:'text',text:'later'}]}]);});
  await tick();
  expect(placeholder()).toBe(en['placeholder.steerQueue']);
  expect(direct.target.querySelector(`button[aria-label="${en['input.stop']}"]`)).toBeNull();
  expect(direct.accessCalls).toContainEqual(['session','s1','session/cancel']);
});

it('the trajectory definition comes from ui-trajectory\'s own registration; with developer tools off the transcript neither takes trajectory focus nor offers inspection',async()=>{
  let enabled=false;
  const listeners=new Set();
  const developerTools={enabled:{getSnapshot:()=>enabled,subscribe:listener=>{listeners.add(listener);return ()=>listeners.delete(listener);}}};
  const d=await desktop({plugins:[chat],records:completedTurn(1,1),extra:ctx=>ctx.provide('configForms',{developerTools})});
  await expect.poll(()=>d.target.querySelector('[data-turn-tail="1"]')).toBeTruthy();
  expect(viewDefinitions.getSnapshot()).toContain(trajectoryViewDefinition);
  const selected=()=>d.target.querySelector('[role="tab"][aria-selected="true"]')?.textContent;
  // The Session view's inject: its inspection hooks and openView, as `conversation.session` receives them.
  const injected=d.slots.entries('conversation.session')[0].inject('s1');
  expect(injected.hooks.inspectCall.getSnapshot()).toBeUndefined();
  // A registered 'trajectory' View is withheld from the offered Views while developer tools are off.
  d.slots.register({name:'conversation.view',id:'trajectory',label:'Trajectory'},Probe);
  const offered=()=>injected.hooks.conversationViews.getSnapshot().map(view=>view.id);
  expect(offered()).not.toContain('trajectory');
  flushSync(()=>injected.openView('trajectory',{kind:'tool-call',callId:'call-1'}));
  await tick();
  expect(selected()).toBe('Chat');
  // Turning developer tools on offers the View: the transcript's trajectory tab takes the focus.
  // The transcript's own tab list follows the switch (its trajectory tab and inspection callbacks appear with it).
  expect(d.target.querySelector('[role="tab"][aria-selected="false"]')).toBeNull();
  enabled=true;
  for(const listener of listeners) listener();
  await tick();
  // The offered Views refresh with the switch (apply.ts:257), and so do the transcript's own tabs.
  expect(offered()).toContain('trajectory');
  expect([...d.target.querySelectorAll('[role="tab"]')].map(tab=>tab.textContent)).toEqual(['Chat','Trajectory']);
  expect(typeof injected.hooks.inspectCall.getSnapshot()).toBe('function');
  flushSync(()=>injected.openView('trajectory',{kind:'tool-call',callId:'call-1'}));
  await tick();
  expect(selected()).toBe('Trajectory');
});

it('assistant occupants get the projected node and the shared owner props; the live step is the projection\'s own node from useChat, folded from the follow stream\'s true deltas',async()=>{
  const nodeProbe={name:'node-probe',inject:['slots'],apply(scope){
    scope.fiber.entry={options:{name:'node-probe/client'}};
    scope.slots.inject('conversation.chat.node',()=>scope.slots.register({name:'conversation.chat.node',key:'assistant-step',priority:-1},NodeProbe));
    scope.slots.inject('conversation.chat.node',()=>scope.slots.register({name:'conversation.chat.node',key:'turn-tail',priority:-1},NodeProbe));
  }};
  // Turn 2 step 1 is open at seq 8 (the follow window is gap-free); the recorded attempt (turn 1 step 1, started after
  // seq -1) is re-based onto it: the opening baseline's active attempt starts after 8 in Turn 2, and the recorded chunk frames follow unchanged up
  // to the unfinished tool calls (revisions 8-12).
  const records=[...completedTurn(1,1),at(7,'turn/start',{turn:2}),at(8,'step/start',{turn:2,step:1})];
  const baseline={...RECORDED.opening,activeAttempt:{...RECORDED.opening.activeAttempt,startedAfterSeq:8,turn:2,step:1}};
  const frames=RECORDED.frames.slice(0,5);
  // The lease reports the Session running; its blocks are never read.
  const output=[{revision:1,running:true,durableCursor:8,active:{attemptId:'ignored',turn:2,step:1,blocks:[{type:'text',text:'IPC'}]}}];
  const d=await desktop({plugins:[chat,nodeProbe],records,output,remoteHistory:{s1:{records,baseline,frames}}});
  await expect.poll(()=>d.target.querySelectorAll('[data-node-probe]').length).toBe(3);
  // The ordinary Session follows its own {kind:'session'} address through the packaged encoder.
  expect(d.remoteSessions.follows).toEqual([{address:{kind:'session',sessionId:'s1'},activate:true,assistantStream:true,
    maxMessages:500,turnWindow:{minMessages:50,minTurns:2}}]);
  const facts=()=>[...d.target.querySelectorAll('[data-node-probe]')].map(node=>JSON.parse(node.getAttribute('data-facts')));
  await expect.poll(()=>facts()[2].blocks?.length).toBe(5);
  const [settled,tail,live]=facts();
  const owner={openFile:'function',inspectCall:'function',inspectRequest:'function',forkAt:'undefined',loadImage:'function',
    useChat:'function',useTurnData:'function',useDisclosure:'function'};
  expect(settled).toMatchObject({location:'step',turn:1,status:'settled',cwd:'/work',owner,tail:true});
  // The Turn tail's dispatch carries the same owner props as the assistant's (ChatNodeSeat.tsx:138-148).
  expect(tail).toMatchObject({cwd:'/work',owner,tail:true});
  expect(typeof tail.key).toBe('string');
  expect(typeof settled.key).toBe('string');
  expect(settled.key.startsWith('assistant-live')).toBe(false);
  // The running step is the 'assistant-step' node the Chat projection folds from the stream's own transients: its
  // anchor is the first transient's seq after cursor 8 (sessions/assistant-stream.js), its time the recorded chunk
  // time, and the unfinished tool calls keep their streamed arguments without a block end.
  expect(live).toMatchObject({location:'step',turn:2,status:'running',cwd:'/work',owner,tail:false});
  expect(live.key.startsWith('assistant-live')).toBe(false);
  // The baseline's six recorded chunks are the transients 8 + 1 - 1/(n+1), n = 1..6; the step anchors at its first
  // content chunk (n = 2, the 'think' reasoning delta recorded at time 101). The unfinished tool calls (revisions 9-12)
  // have argument deltas only, so their projected argsRaw stays empty (assistant.ts:134).
  expect({anchorSeq:live.anchorSeq,time:live.time,blocks:live.blocks}).toEqual({anchorSeq:8 + 1 - 1 / 3,time:101,blocks:[
    {kind:'reasoning',text:'thinking'},{kind:'text',text:'hello back'},{kind:'text',text:'other index'},
    {kind:'tool-call',callId:'call-1',name:'read',argsRaw:''},{kind:'tool-call',callId:'',name:'',argsRaw:''}]});
});

it('an ordinary Session whose Host refuses session/follow reads its durable history through the lease, without a rebuilt live step',async()=>{
  const nodeProbe={name:'node-probe',inject:['slots'],apply(scope){
    scope.fiber.entry={options:{name:'node-probe/client'}};
    scope.slots.inject('conversation.chat.node',()=>scope.slots.register({name:'conversation.chat.node',key:'assistant-step',priority:-1},NodeProbe));
  }};
  const records=[...completedTurn(1,1),at(10,'turn/start',{turn:2}),at(11,'step/start',{turn:2,step:1})];
  const output=[{revision:1,running:true,durableCursor:11,active:{attemptId:'a-1',turn:2,step:1,blocks:[{type:'text',text:'Streaming'}]}}];
  const d=await desktop({plugins:[chat,nodeProbe],records,output,remoteHistory:{s1:{refuse:true}}});
  await expect.poll(()=>d.target.querySelectorAll('[data-node-probe]').length).toBe(1);
  // Refused at the Host whether or not the encoder carried the request (the packaged default branch answers alike).
  await new Promise(resolve=>setTimeout(resolve,50));
  // Only the settled Turn 1 step: the IPC blocks are not turned into stream chunks.
  expect([...d.target.querySelectorAll('[data-node-probe]')].map(node=>JSON.parse(node.getAttribute('data-facts')).status)).toEqual(['settled']);
  expect(d.target.textContent).not.toContain('Streaming');
});
