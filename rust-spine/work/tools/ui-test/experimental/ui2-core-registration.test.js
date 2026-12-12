// ui2-core registration: the product hosts of steps 1 and 2 elect real experimental plugin entries. Each bench is a
// cordis Context with a real SlotRegistry, the product locale and a real UiSession (app/src/session-scope) over the
// original ui-session spec's Session controller bench (session-bench.js), with the ui-conversation half
// (app/src/composer/plugin.js) and the ui-chat half (app/src/transcript-reasoning/plugin.js) installed as the
// Loader installs plugins, plus one experimental register.js. Remotes are stubs. A root probe stands in for the
// desktop main area: it renders the `conversation.content` Factory for the main Session (or the Chat nodes, or the
// sidechat slot). The Session's shared conversation object (conversation-session.js) is published with a draft, as
// OpenedSession publishes it. Each test checks that the plugin's component renders inside the named product host.
import {afterEach,expect,it} from 'vitest';
import {flushSync} from 'svelte';
import {get,writable} from 'svelte/store';
import {createDraftPool} from '../../../app/src/composer/draft-pool.js';
import RootOutlet from '../../../app/src/RootOutlet.svelte';
import {mountComponent} from '../mount.svelte.js';
import {Context} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {installProductLocale} from '../../../app/src/product-locale.js';
import {apply as sessionApply} from '../../../app/src/session-scope/index.js';
import {scopeOf} from '../../../app/src/client-modules/packages/api/session-controller/src/client/scope.js';
import {createSessionsBench,roots,sessionId} from './session-bench.js';
import {createConversationSession} from '../../../app/src/composer/conversation-session.js';
import * as conversation from '../../../app/src/composer/plugin.js';
import * as chat from '../../../app/src/transcript-reasoning/plugin.js';
import * as voice from '../../../app/src/experimental/client-ui-voice-input/register.js';
import * as readAloud from '../../../app/src/experimental/client-ui-read-aloud/register.js';
import * as cot from '../../../app/src/experimental/client-ui-cot-translation/register.js';
import * as mods from '../../../app/src/experimental/client-ui-claude-code-mods/register.js';
import * as sidechat from '../../../app/src/experimental/client-ui-sidechat/register.js';
import {stubConfigForm} from '../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/config-form.ts';
import RootProbe from './ui2-core-root-probe.svelte';
import {completedTurn,serveHistory} from './ui2-core-history.js';
import * as approvalModule from '../../../app/src/approval/plugin.js';
// approval/plugin.js exports no module name; the Loader names it from its catalog row.
const approval={...approvalModule,name:'@deepseek-ai/dsh-client-ui-approval'};
import ApprovalPanel from '../../../app/src/approval/ApprovalPanel.svelte';
import {PendingApproval} from '../../../app/src/client-modules/packages/client/ui-approval/src/client/contract/slots.js';
import Shortcuts from '../../../app/src/ported/packages/client/shortcuts/src/client/index.js';
import {createDocumentPortal} from '../../../app/src/renderer-host.js';

const cleanups=[];
afterEach(async()=>{for(const cleanup of cleanups.splice(0).reverse()) await cleanup();document.body.replaceChildren();for(const root of roots.splice(0)) await root.fiber.dispose?.();});
const tick=async(n=10)=>{for(let i=0;i<n;i++){await new Promise(r=>setTimeout(r));flushSync();}};
function idleStream() {
  let end;
  const ended=new Promise(resolve=>{end=resolve;});
  return {async *[Symbol.asyncIterator](){await ended;},dispose:async()=>{end();}};
}
function draftStore() {
  const store=writable({text:'',attachments:[],uploads:{},sending:false,stopping:false,error:''});
  return Object.assign(store,{setText:text=>store.update(v=>({...v,text})),add(){},remove(){},retry(){},send(){},stop(){}});
}
/** The read-aloud status stream reports synthesis ready once; other streams stay idle. */
function streamFor(options) {
  if(options.name!=='Read-aloud status') return idleStream();
  let end;
  const ended=new Promise(resolve=>{end=resolve;});
  return {async *[Symbol.asyncIterator](){yield {value:{state:'ready'},accept(){}};await ended;},dispose:async()=>{end();}};
}
const BAND={generation:3,tree:[{type:'Text',props:{},children:['Weather: sunny']}]};
const namespaces={
  speech:{follow:()=>idleStream(),transcribe:async()=>({ok:true,value:''}),configure:async()=>({ok:true}),prepare:async()=>({ok:true}),
    cancelPreparation:async()=>({ok:true})},
  readAloud:{follow:()=>idleStream(),plan:async()=>({ok:true,value:[]}),synthesize:()=>idleStream(),sample:()=>idleStream(),
    configure:async()=>({ok:true})},
  cotTranslation:{limits:async()=>({ok:true,value:{preferences:{provider:'bing',targetLanguage:'auto'},maxTextChars:4000,
    availableProviders:['bing']}}),translate:async()=>({ok:true,value:'translated'})},
  claudeCodeMods:{watchBand:()=>({async *[Symbol.asyncIterator](){yield BAND;await new Promise(()=>{});},dispose(){}}),
    pressBand:async()=>({ok:true,value:BAND})},
};

/** Install a plugin module the way the Loader names it (the registry reads the module id from the fiber entry). */
function install(ctx,module,services) {
  return ctx.plugin({name:module.name,inject:services??module.inject,apply(plugin){
    plugin.fiber.entry={options:{name:module.name+'/client'}};
    return module.apply(plugin);
  }});
}

async function bench({plugins=[],mode='content',children={},tail,extra,withConversation=true,main='s1',prepublish=true,records,rows={},surfaces={}}={}) {
  const history=records ? await serveHistory(records) : undefined;
  if(history) cleanups.push(history.cleanup);
  const prompts=[];
  const ctx=new Context();
  const sessions=createSessionsBench(ctx);
  sessions.sessions.scopeOf=scopeOf;
  ctx.provide('sessions',sessions.sessions);
  ctx.provide('remoteAccess',{source:()=>({getSnapshot:()=>true,subscribe:()=>()=>{}})});
  ctx.provide('remote',{$mount:async()=>async()=>{},$on:()=>()=>{},$stream:streamFor,...namespaces,
    session:{modelCatalog:()=>new Promise(()=>{}),selectModel:async()=>({ok:true}),cancel:async()=>({ok:true}),
      prompt:async request=>{prompts.push(request);return {ok:true,value:{accepted:true}};}}});
  for(const [key,value] of Object.entries(namespaces)) ctx.provide('remote.'+key,value);
  ctx.provide('configForms',{get:()=>stubConfigForm().scope});
  extra?.(ctx);
  const slots=new SlotRegistry(ctx);
  const locale=installProductLocale(ctx,{languages:['en']});
  slots.installLocale(locale);
  sessionApply(ctx);
  // ui-session-status's `sessionStatus` root hook over the UiSession's pending interactions (status.ts:174-192).
  let pending,status;
  const sessionStatus={getSnapshot:()=>{
    const next=ctx.uiSession.pendingInteractions.getSnapshot();
    if(next!==pending){pending=next;status=new Map([...next].map(([id,value])=>[id,{pendingInteraction:value}]));}
    return status;
  },subscribe:listener=>ctx.uiSession.pendingInteractions.subscribe(listener)};
  slots.provideRoot({hooks:{sessionStatus},keyedHooks:{},props:{useDocumentPortal:()=>createDocumentPortal(document)}});
  const binding=sessions.binding(sessionId(main));
  sessions.setMainView(binding.sessionId,1);
  // Session list facts (a child's creator) and desktop surfaces already open (their Workspace), as WorkspaceSessions
  // publishes an opened Session.
  sessions.sessions.list.update(draft=>{for(const [id,patch] of Object.entries(rows)) draft.byId[id]={...draft.byId[id],id,...patch};});
  const surfaceDisposers=Object.entries(surfaces).map(([id,workspaceId])=>
    createConversationSession({sessionId:id,draft:draftStore(),transcript:{workspaceId}}).publish());
  const draft=draftStore();
  const shared=createConversationSession({sessionId:main,draft});
  const unpublish=prepublish ? shared.publish() : () => {};
  if(withConversation) await install(ctx,conversation).await?.();
  await install(ctx,chat).await?.();
  for(const plugin of plugins) await install(ctx,plugin).await?.();
  // The layout root declares 'main' (shell-views/layout-plugin.js:52); the conversation group lives with it.
  slots.register({name:'root',locale:chat.NS,children:{main:{kind:'keyed',scope:'root'},...children},inject:()=>({mode,tail})},RootProbe);
  const host=slots.hostFace();
  await tick();
  const target=document.body.appendChild(document.createElement('div'));
  const view=mountComponent(RootOutlet,target,{registry:host,owner:{}});
  await tick(20);
  return {ctx,host,shared,draft,target,prompts,history,dispose:async()=>{
    await view.destroy();unpublish();for(const dispose of surfaceDisposers) dispose();await ctx.fiber.dispose?.();}};
}
const slot=(name,root=document)=>root.querySelector(`[data-slot="${name}"]`);
/** A plugin's occupants of a slot: the single outlet itself, or its list items. */
const pluginItems=(name,module)=>[...document.querySelectorAll(`[data-slot="${name}"][data-plugin="${module}"], [data-slot="${name}"] > [data-plugin="${module}"]`)];

it('sidechat renders the conversation.content Factory as an embedded Conversation with its fixed Chat view',async()=>{
  const b=await bench({plugins:[sidechat],mode:'sidechat',children:{'sidechat.conversation':{kind:'single',scope:'session'}},
    extra:ctx=>{
      ctx.provide('resources',{register:()=>()=>{}});
      ctx.provide('sidebarRight',{mounted:{getSnapshot:()=>undefined,subscribe:()=>()=>{}}});
      ctx.provide('sidebarRightTabs',{register:()=>()=>{}});
      ctx.provide('commandUi',{register:()=>()=>{}});
    }});
  try {
    const outlet=slot('sidechat.conversation');
    expect(outlet.getAttribute('data-plugin')).toBe(sidechat.name);
    const factory=outlet.querySelector('[data-slot-factory="conversation.content"]');
    expect(factory.getAttribute('data-plugin')).toBe(conversation.name);
    const content=factory.querySelector('[data-conversation-content]');
    expect(content.className).toMatch(/embeddedBody/);
    // SidechatChatView fills the Factory's `views` local slot and renders the strict conversation.session slot.
    expect(slot('conversation.session',content).getAttribute('data-plugin')).toBe(conversation.name);
    expect(content.querySelectorAll('[data-composer-card]').length).toBe(1);
  } finally {await b.dispose();}
});

const SIDECHAT_SERVICES=ctx=>{
  ctx.provide('resources',{register:()=>()=>{}});
  ctx.provide('sidebarRight',{mounted:{getSnapshot:()=>undefined,subscribe:()=>()=>{}}});
  ctx.provide('sidebarRightTabs',{register:()=>()=>{}});
  ctx.provide('commandUi',{register:()=>()=>{}});
};
const childBench=options=>bench({plugins:[sidechat],mode:'sidechat',children:{'sidechat.conversation':{kind:'single',scope:'session'}},
  main:'child-1',prepublish:false,extra:SIDECHAT_SERVICES,...options});

it('an embedded child Session gets its own transcript and draft: it reads its history under its creator\'s Workspace and sends its own message',async()=>{
  const b=await childBench({rows:{'child-1':{parentSessionId:'parent-1'}},surfaces:{'parent-1':'w-parent','other-1':'w-other'},
    records:{'child-1':{workspace:'w-parent',records:completedTurn(1,1,{prompt:'Child question',reply:'Child answer'})}}});
  try {
    const content=document.querySelector('[data-conversation-content]');
    expect(content.getAttribute('data-conversation-session')).toBe('child-1');
    // The Chat view renders the child's own transcript through the plugin-owned shared object, opened under the
    // Workspace of the Session that created it (not the other open Session's).
    await expect.poll(()=>content.textContent).toContain('Child answer');
    expect(content.textContent).toContain('Child question');
    expect(b.history.opens).toEqual([{workspaceId:'w-parent',sessionId:'child-1'}]);
    const view=slot('conversation.view',content);
    expect(view.querySelector('[data-plugin="'+chat.name+'"]')).toBeTruthy();
    // The composer edits and sends the child's draft.
    expect(content.querySelectorAll('[data-composer-card]').length).toBe(1);
    const textarea=content.querySelector('[data-composer-card] textarea');
    expect(textarea.disabled).toBe(false);
    flushSync(()=>{textarea.value='Child follow-up';textarea.dispatchEvent(new Event('input',{bubbles:true}));});
    flushSync(()=>textarea.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true,cancelable:true})));
    await tick();
    expect(b.prompts.map(request=>[request.sessionId,request.content])).toEqual([['child-1',[{type:'text',text:'Child follow-up'}]]]);
    await expect.poll(()=>textarea.value).toBe('');
  } finally {await b.dispose();}
});

it('a child Session with no known creator does not open history under another Session\'s Workspace',async()=>{
  const b=await childBench({surfaces:{'other-1':'w-other'},records:{'child-1':{workspace:'w-parent',records:[]}}});
  try {
    const content=document.querySelector('[data-conversation-content]');
    await expect.poll(()=>content.textContent).toContain('Session workspace unknown');
    expect(b.history.opens).toEqual([]);
  } finally {await b.dispose();}
});

it('the child keeps one draft when the desktop opens the same Session: the desktop pool resolves the plugin\'s draft',async()=>{
  const b=await childBench({rows:{'child-1':{parentSessionId:'parent-1'}},surfaces:{'parent-1':'w-parent'},
    records:{'child-1':{workspace:'w-parent',records:[]}}});
  try {
    const textarea=document.querySelector('[data-conversation-content] [data-composer-card] textarea');
    flushSync(()=>{textarea.value='unsent child text';textarea.dispatchEvent(new Event('input',{bubbles:true}));});
    // WorkspaceSessions' pool (a separate pool, as the desktop surface creates it) asks for the same Session.
    const desktop=createDraftPool({uploads:()=>undefined,prompt:()=>new Promise(()=>{}),cancel:async()=>({ok:true})});
    const draft=desktop.forSession('child-1');
    expect(get(draft).text).toBe('unsent child text');
    flushSync(()=>draft.setText('edited on the desktop'));
    await tick();
    expect(textarea.value).toBe('edited on the desktop');
    // The desktop surface closing leaves the plugin's draft working.
    desktop.dispose();
    flushSync(()=>{textarea.value='still the same draft';textarea.dispatchEvent(new Event('input',{bubbles:true}));});
    expect(textarea.value).toBe('still the same draft');
  } finally {await b.dispose();}
});

it('voice-input occupies the composer activity seat; it registers no overlay or dock entry',async()=>{
  const b=await bench({plugins:[voice]});
  try {
    const [item]=pluginItems('conversation.input.activity',voice.name);
    expect(item).toBeTruthy();
    expect(item.closest('[data-composer-card]')).toBeTruthy();
    expect(item.querySelector('button')).toBeTruthy();
    expect(pluginItems('conversation.input.overlay',voice.name)).toEqual([]);
    expect(pluginItems('conversation.input.dock',voice.name)).toEqual([]);
    expect(b.host.entriesOf('conversation.input.activity').map(e=>e.module)).toEqual([voice.name]);
  } finally {await b.dispose();}
});

it('claude-code-mods draws its band in the input dock beside the queue entry',async()=>{
  const b=await bench({plugins:[mods]});
  try {
    expect(b.host.entriesOf('conversation.input.dock').map(e=>[e.module,e.options.id,e.options.order]))
      .toEqual(expect.arrayContaining([[conversation.name,'queue',20],[mods.name,'claude-code-mods',20]]));
    const [item]=pluginItems('conversation.input.dock',mods.name);
    expect(item.querySelector('[data-generation="3"]').textContent).toContain('Weather: sunny');
    // The dock sits above the bar inside the composer stack (ConversationContent.tsx:171-180).
    const dock=slot('conversation.input.dock');
    const bar=slot('conversation.composer.bar');
    expect(dock.compareDocumentPosition(bar)&Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  } finally {await b.dispose();}
});

// The 'turn-tail' node owner props as SessionTranscript passes them: the projected node and its Turn facts.
const TAIL_DATA={turn:1,seq:10,time:Date.UTC(2026,0,2,3,5),branchUnavailable:false,
  closing:{blocks:[{kind:'text',text:'Answer'}],time:Date.UTC(2026,0,2,3,4),finalNode:{seq:8,messageId:'msg-1'}}};
const TAIL={node:{kind:'turn-tail',key:'tail',data:TAIL_DATA},
  useTurnData:key=>({endsWithResponse:true,hasLaterChatNode:false})[key]};
// Without the ui-conversation half no Chat view entry declares `conversation.chat.node`; the probe declares it as
// ChatView does (transcript-reasoning/plugin.js) and calls it as SessionTranscript does through renderChatNode.
const chatChildren={'conversation.chat.node':{kind:'keyed',scope:'session'}};

it('cot-translation fills the reasoning row body and renders the reasoning content Factory inside it',async()=>{
  const b=await bench({plugins:[cot],mode:'chat',children:chatChildren,tail:TAIL,withConversation:false});
  try {
    const step=document.querySelector('[data-probe-step]');
    expect(slot('conversation.chat.node',step).getAttribute('data-plugin')).toBe(chat.name);
    flushSync(()=>step.querySelector('[data-disclosure-row]').click());
    await tick();
    const body=slot('conversation.chat.reasoning.body',step);
    expect(body.getAttribute('data-plugin')).toBe(cot.name);
    const translation=body.querySelector('[data-cot-translation]');
    expect(translation).toBeTruthy();
    const factory=translation.querySelector('[data-slot-factory="conversation.chat.reasoning.content"]');
    expect(factory.getAttribute('data-plugin')).toBe(chat.name);
    expect(factory.textContent).toContain('translated');
  } finally {await b.dispose();}
});

it('read-aloud adds its action to the Turn tail assistant actions for the closing message',async()=>{
  const b=await bench({plugins:[readAloud],mode:'chat',children:chatChildren,tail:TAIL,withConversation:false});
  try {
    const tail=document.querySelector('[data-probe-tail] [data-turn-tail="1"]');
    expect(tail.getAttribute('data-actions-reveal')).toBe('always');
    const [item]=pluginItems('conversation.chat.assistant-actions',readAloud.name);
    expect(tail.contains(item)).toBe(true);
    expect(item.querySelector('button')).toBeTruthy();
  } finally {await b.dispose();}
});

it('approval: the pending ApprovalPanel is elected through the conversation.composer chain of the content host',async()=>{
  const b=await bench({plugins:[approval],extra:ctx=>ctx.plugin(Shortcuts,{stopSequenceMs:500})});
  try {
    const [entry]=b.host.entriesOf('conversation.composer');
    expect(entry).toMatchObject({module:approval.name,component:ApprovalPanel});
    const chain=slot('conversation.composer');
    const fallback=chain.querySelector(':scope > [data-chain-overlay-fallback]');
    // Nothing pending: the composer stack is the visible fallback and no panel is drawn.
    expect(fallback.getAttribute('style')).toBe('display: contents;');
    expect(fallback.querySelectorAll('[data-composer-card]').length).toBe(1);
    expect(chain.querySelector('[data-approval-key]')).toBeNull();
    // The test's own pending-interaction domain publishes a request, as plugin.js's remote listener does.
    const publish=b.ctx.uiSession.registerPendingInteraction(()=>0);
    const pending=new PendingApproval('s1',{toolName:'bash',callId:'call-1',reason:'needs access'});
    const remove=publish(pending,async()=>{pending.delegate();});
    await tick();
    expect(chain.querySelector('[data-approval-key]')).toBeTruthy();
    // The chain keeps the composer mounted under the panel (overlay), hidden while the panel is elected.
    expect(fallback.getAttribute('style')).toBe('display: none;');
    expect(document.querySelectorAll('[data-composer-card]').length).toBe(1);
    remove();
    await tick();
    expect(chain.querySelector('[data-approval-key]')).toBeNull();
    expect(fallback.getAttribute('style')).toBe('display: contents;');
  } finally {await b.dispose();}
});
