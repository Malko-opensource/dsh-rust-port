// ui2-core registration: the product hosts of steps 1 and 2 elect real experimental plugin entries. Each bench is a
// cordis Context with a real SlotRegistry, the product locale and a real UiSession (app/src/session-scope) over the
// original ui-session spec's Session controller bench (session-bench.js), with the ui-conversation half
// (app/src/composer/plugin.js) and the ui-chat half (app/src/transcript-reasoning/plugin.js) installed as the
// Loader installs plugins, plus one experimental register.js. Remotes are stubs. A root probe stands in for the
// desktop main area: it renders the `conversation.content` Factory for the main Session (or the Chat nodes, or the
// sidechat slot). The Session's shared conversation object (conversation-session.js) is published with a draft, as
// OpenedSession publishes it. Each test checks that the plugin's component renders inside the named product host.
import {composerInput,pressIn,textOf,typeIn} from './ui2-core-composer.js';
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
import {createScope,scopeOf} from '../../../app/src/client-modules/packages/api/session-controller/src/client/scope.js';
import {ConversationService} from '../../../app/src/composer/conversation-service.js';
import {createSessionsBench,roots,sessionId} from './session-bench.js';
import {conversationViewsFace,createConversationSession} from '../../../app/src/composer/conversation-session.js';
import * as conversation from '../../../app/src/composer/plugin.js';
import * as chat from '../../../app/src/transcript-reasoning/plugin.js';
import * as voice from '../../../app/src/experimental/client-ui-voice-input/register.js';
import * as readAloud from '../../../app/src/experimental/client-ui-read-aloud/register.js';
import * as cot from '../../../app/src/experimental/client-ui-cot-translation/register.js';
import * as mods from '../../../app/src/experimental/client-ui-claude-code-mods/register.js';
import * as sidechat from '../../../app/src/experimental/client-ui-sidechat/register.js';
import * as toolPlugin from '../../../app/src/tool/plugin.js';
import TextNodeProbe from './ui2-core-text-node-probe.svelte';
import PlaceholderProbe from './ui2-core-placeholder-probe.svelte';
import {createContextMenuBindings} from '../../../app/src/client-modules/packages/client/ui-context-menu/src/client/trigger.js';
const contextMenuBindings=createContextMenuBindings(()=>{},()=>true);
import * as statisticsModule from '../../../app/src/statistics/index.js';
// statistics/index.js exports no module name; the Loader names it from its catalog row.
const statistics={...statisticsModule,name:'@deepseek-ai/dsh-experimental-client-ui-stats'};
import {UiConversation} from '../../../app/src/composer/ui-conversation.js';
import {viewDefinitions} from '../../../app/src/composer/conversation-session.js';
import {trajectoryViewDefinition} from '../../../app/src/client-modules/packages/client/ui-trajectory/src/client/trajectory-snapshot-builder.js';
import {stubConfigForm} from '../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/config-form.ts';
import RootProbe from './ui2-core-root-probe.svelte';
import ViewProbe from './ui2-core-view-probe.svelte';
import Probe from './ui2-core-probe.svelte';
import KitProbe from './ui2-core-kit-probe.svelte';
import {HiddenCardBlock} from '../../../app/src/action-cards/HiddenCardBlock.js';
import {at,completedTurn,serveHistory,serveRemoteHistory} from './ui2-core-history.js';
import * as approvalModule from '../../../app/src/approval/plugin.js';
// approval/plugin.js exports no module name; the Loader names it from its catalog row.
const approval={...approvalModule,name:'@deepseek-ai/dsh-client-ui-approval'};
import ApprovalPanel from '../../../app/src/approval/ApprovalPanel.svelte';
import {PendingApproval} from '../../../app/src/client-modules/packages/client/ui-approval/src/client/contract/slots.js';
import Shortcuts from '../../../app/src/ported/packages/client/shortcuts/src/client/index.js';
import {createDocumentPortal} from '../../../app/src/renderer-host.js';

const cleanups=[];
// jsdom Ranges have no layout; the original's DOM test setup (scripts/test-dom-environment.ts) gives them empty rects.
Range.prototype.getBoundingClientRect??=function(){return {x:0,y:0,width:0,height:0,top:0,left:0,right:0,bottom:0,toJSON(){}};};
Range.prototype.getClientRects??=function(){return [];};
afterEach(async()=>{localStorage.clear();for(const cleanup of cleanups.splice(0).reverse()) await cleanup();document.body.replaceChildren();for(const root of roots.splice(0)) await root.fiber.dispose?.();});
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

async function bench({plugins=[],mode='content',children={},tail,extra,withConversation=true,main='s1',prepublish=true,records,rows={},surfaces={},workspaces,remoteHistory={},projectionsBySession}={}) {
  const history=records ? await serveHistory(records) : undefined;
  if(history) cleanups.push(history.cleanup);
  const prompts=[],subagentPrompts=[],interrupts=[];
  const remote=serveRemoteHistory(remoteHistory);
  const ctx=new Context();
  const sessions=createSessionsBench(ctx);
  sessions.sessions.scopeOf=scopeOf;
  // ClientSessions.sessionOf (sessions/service.ts): the live Session whose retained generation owns the tagged scope.
  sessions.sessions.sessionOf=actx=>{
    const id=scopeOf(actx);
    const current=id===undefined ? undefined : sessions.sessions.binding(id);
    return current!==undefined&&current.ctx===actx ? current.session : undefined;
  };
  ctx.provide('sessions',sessions.sessions);
  ctx.provide('remoteAccess',{source:()=>({getSnapshot:()=>true,subscribe:()=>()=>{}})});
  ctx.provide('remote',{$host:{home:'/home/me',isLoopback:true},$mount:async()=>async()=>{},$on:()=>()=>{},
    $stream:options=>options.name==='session event stream' ? remote.stream(options) : streamFor(options),...namespaces,
    session:{modelCatalog:()=>new Promise(()=>{}),selectModel:async()=>({ok:true}),cancel:async()=>({ok:true}),
      prompt:async request=>{prompts.push(request);return {ok:true,value:{accepted:true}};},
      follow:(request,signal)=>remote.follow(request,signal),page:request=>remote.page(request)},
    subagents:{prompt:async request=>{subagentPrompts.push(request);return {ok:true,value:{}};},
      interruptByUser:async childSessionId=>{interrupts.push(childSessionId);return {ok:true};}}});
  for(const [key,value] of Object.entries(namespaces)) ctx.provide('remote.'+key,value);
  ctx.provide('configForms',{get:()=>stubConfigForm().scope});
  // The `workspaces` service's list (workspace-controller.js `list`): {items: [{workspaceId, sessionIds}]}.
  if(workspaces) ctx.provide('workspaces',{list:{getSnapshot:()=>({phase:'ready',items:workspaces}),subscribe:()=>()=>{}}});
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
  slots.provideRoot({hooks:{sessionStatus},keyedHooks:{},props:{useDocumentPortal:()=>createDocumentPortal(document),
    // The context-menu plugin's root prop (context-menu/index.js:141), which the Tool rows' file links read.
    useContextMenu:()=>contextMenuBindings}});
  const binding=sessions.binding(sessionId(main));
  sessions.setMainView(binding.sessionId,1);
  // Session list facts (a child's creator) and desktop surfaces already open (their Workspace), as WorkspaceSessions
  // publishes an opened Session.
  sessions.sessions.list.update(draft=>{
    for(const [id,patch] of Object.entries(rows)) draft.byId[id]={...draft.byId[id],id,...patch};
    if(projectionsBySession) draft.projectionsBySession=projectionsBySession;
  });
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
  return {ctx,sessions,host,shared,draft,target,prompts,subagentPrompts,interrupts,remote,history,dispose:async()=>{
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

it('provides the uiConversation service from the sessions service: View registry, binding(sessionId | binding) with target(), imageUrl and the Session-scoped conversation hook',async()=>{
  const b=await bench({plugins:[statistics]});
  try {
    const service=b.ctx.get('uiConversation');
    expect(service).toBeInstanceOf(UiConversation);
    // ui-trajectory registers its View definition on the service's registry; openView and inspection read it.
    expect(service.views.entries()).toContain(trajectoryViewDefinition);
    expect(viewDefinitions.getSnapshot().filter(definition=>definition.target==='trajectory')).toEqual([trajectoryViewDefinition]);
    // statistics (inject: sessions, uiConversation) loads and registers its 'stats' View on the same registry.
    expect(service.views.entries().map(definition=>definition.target)).toContain('stats');
    const sessions=b.ctx.get('sessions');
    const owner=sessions.binding('s1');
    const conversationBinding=service.binding('s1');
    expect(service.binding(owner)).toBe(conversationBinding);
    expect(()=>service.binding('missing')).toThrow('uiConversation.binding: unknown session "missing"');
    // The Session-scoped `conversation` hook is that binding's snapshot (apply.ts:316-333).
    expect(b.ctx.uiSession.adapter.current.getSnapshot().hooks.conversation).toBe(conversationBinding.snapshot);
    // The stats tab's inject reads binding(id).target('stats'): it folds the Session window while a reference retains
    // the `conversation` facet, and the first subscriber activates the target.
    const injected=b.ctx.get('slots').entries('conversation.view').find(entry=>entry.options.id==='stats').inject('s1');
    expect(typeof injected.hooks.stats.getSnapshot).toBe('function');
    const target=conversationBinding.target('stats');
    expect(conversationBinding.target('stats')).toBe(target);
    const stop=target.subscribe(()=>{});
    expect(target.getSnapshot()).toBeUndefined();
    sessions.retainInfo('s1').set({referenceCount:1,retainedBy:{mainView:1},retainedFacets:{conversation:1}});
    expect(target.getSnapshot()).toBeDefined();
    expect(conversationBinding.snapshot.getSnapshot().activeTargets).toBeInstanceOf(Set);
    owner.eventSource.append(at(1,'turn/start',{turn:1}));
    expect(conversationBinding.openTurn.getSnapshot()).toBe(1);
    stop();
    // imageUrl reads through the cache bound to the Session binding.
    await expect(service.imageUrl('missing',{attachmentId:'x'})).rejects.toThrow('unknown session "missing"');
  } finally {await b.dispose();}
});

it('the Chat target is registered on the public uiConversation service, so binding(id).target(\'chat\') reads Chat Nodes as Session Inspector does',async()=>{
  const b=await bench();
  try {
    const service=b.ctx.get('uiConversation');
    // ui-chat registers its Chat View and business Definitions on the public service (register.ts:22-40).
    expect(service.views.entries().map(definition=>definition.target)).toContain('chat');
    const sessions=b.ctx.get('sessions');
    const owner=sessions.binding('s1');
    const binding=service.binding('s1');
    sessions.retainInfo('s1').set({referenceCount:1,retainedBy:{mainView:1},retainedFacets:{conversation:1}});
    // Session Inspector's Chat rows (chat-node/model.js:62-82): activate 'chat', then read snapshot.views.get('chat').
    binding.activate('chat');
    for(const record of completedTurn(1,1)) owner.eventSource.append(record);
    await expect.poll(()=>binding.snapshot.getSnapshot().views.get('chat')?.nodes.values().map(node=>node.kind))
      .toEqual(expect.arrayContaining(['user','assistant-step','turn-tail']));
    const chat=binding.target('chat').getSnapshot();
    expect(chat).toBe(binding.snapshot.getSnapshot().views.get('chat'));
    const user=chat.nodes.values().find(node=>node.kind==='user');
    expect(user.anchorSeq).toBe(2);
    expect(chat.locations.getTurn(1)).toContain(user.key);
  } finally {await b.dispose();}
});

it('publishes the scope-addressed conversation service: a retained Session scope\'s get(\'conversation\') reaches its input facade (insertQuote, setDraft, state, draft initialization)',async()=>{
  const b=await bench();
  try {
    const sessions=b.ctx.get('sessions');
    // The retained generation's binding and its tagged Session scope (ClientSessions binds each generation's scope).
    const binding=sessions.binding('s1');
    const {ctx:scope}=createScope(b.ctx,'s1');
    binding.ctx=scope;
    const conversation=scope.get('conversation');
    expect(conversation).toBeInstanceOf(ConversationService);
    // forge review-mount.js:129-138 / register.js:228-236: resolve the input for the scope, then quote into it.
    const input=conversation.input.for(scope);
    expect(conversation.input.for(scope)).toBe(input);
    expect(input.state.getSnapshot().draft).toBe('');
    input.setDraft('Look at this');
    expect(get(b.draft).text).toBe('Look at this');
    expect(input.insertQuote('## User Comment 1\nLine two',{label:'Comment',title:'t',detail:'d',body:''})).toBe(true);
    // The quote's model-visible Markdown (formatQuoteText) and its separating space at the caret (the text's end).
    expect(get(b.draft).text).toBe('Look at this> ## User Comment 1\n> Line two ');
    expect(input.state.getSnapshot().draft).toBe(get(b.draft).text);
    expect(input.insertQuote('   ')).toBe(false);
    // Draft initialization (input/facade.ts:357-372).
    expect(conversation.input.requestDraftInitialization(binding,{prompt:'Fresh'})).toBe('preserved');
    // append adds one paragraph (editor/runtime.ts appendDraft; paragraphs are joined by one line break).
    expect(conversation.input.requestDraftInitialization(binding,{prompt:'More',whenDraftExists:'append'})).toBe('applied');
    expect(get(b.draft).text).toBe('Look at this> ## User Comment 1\n> Line two \nMore');
    expect(conversation.input.requestDraftInitialization(binding,{prompt:'Fresh',clearPreviousDraft:true})).toBe('applied');
    expect(get(b.draft).text).toBe('Fresh');
    // A whitespace-only draft exists: keep preserves it, as does a request without a prompt over an empty draft.
    input.setDraft('  ');
    expect(conversation.input.requestDraftInitialization(binding,{prompt:'Fresh'})).toBe('preserved');
    expect(get(b.draft).text).toBe('  ');
    input.setDraft('');
    expect(conversation.input.requestDraftInitialization(binding,{})).toBe('preserved');
    expect(conversation.input.requestDraftInitialization(binding,{whenDraftExists:'append'})).toBe('preserved');
    expect(conversation.input.requestDraftInitialization(binding,{prompt:'Seed'})).toBe('applied');
    expect(get(b.draft).text).toBe('Seed');
    // A root context has no Session to address; a scope that is not the retained generation's is refused.
    expect(()=>b.ctx.get('conversation').input.for(b.ctx)).toThrow('requires a retained Session scope');
    expect(()=>conversation.input.for(createScope(b.ctx,'s1').ctx)).toThrow('requires a retained Session scope');
    expect(()=>conversation.input.requestDraftInitialization({sessionId:'s1'},{prompt:'x'})).toThrow('requires a retained Session binding');
  } finally {await b.dispose();}
});

it('draft initialization reads the current draft after a subscription starts: a whitespace draft is kept (ui2j blocker repro)',async()=>{
  const b=await bench();
  try {
    const sessions=b.ctx.get('sessions');
    const binding=sessions.binding('s1');
    const {ctx:scope}=createScope(b.ctx,'s1');
    binding.ctx=scope;
    const conversation=scope.get('conversation');
    const input=conversation.input.for(scope);
    input.setDraft('  ');
    const stop=input.state.subscribe(()=>{});
    try {
      expect(input.state.getSnapshot().draft).toBe('  ');
      expect(conversation.input.requestDraftInitialization(binding,{prompt:'New task'})).toBe('preserved');
      expect(get(b.draft).text).toBe('  ');
    } finally {stop();}
  } finally {await b.dispose();}
});

it('a republished shared object for the same Session shares its input shell: the facade keeps addressing the one editor',async()=>{
  const b=await bench();
  try {
    const sessions=b.ctx.get('sessions');
    const binding=sessions.binding('s1');
    const {ctx:scope}=createScope(b.ctx,'s1');
    binding.ctx=scope;
    const input=scope.get('conversation').input.for(scope);
    input.setDraft('ABC');
    const span=input.captureInsertion();
    // The composer remounts: a new shared object for the Session over the same draft finds the same shell and editor
    // (input/hub.ts keeps one shell per binding; the product keeps one per draft).
    const replacement=createConversationSession({sessionId:'s1',draft:b.draft});
    const unpublish=replacement.publish();
    try {
      expect(replacement.keyboard).toBe(b.shared.keyboard);
      // A span captured before the document changed no longer applies (facade.ts actions.insertText, draftRev).
      input.setDraft('XYZ');
      expect(input.insertText('late',span)).toBe(false);
      expect(get(b.draft).text).toBe('XYZ');
      // A span captured from the current document inserts at its caret.
      expect(input.insertText('!',input.captureInsertion())).toBe(true);
      expect(get(b.draft).text).toBe('XYZ!');
    } finally {unpublish();}
  } finally {await b.dispose();}
});

it('an existing input-state subscriber follows the republished object: the replacement\'s queue change reaches it',async()=>{
  const b=await bench();
  try {
    const sessions=b.ctx.get('sessions');
    const binding=sessions.binding('s1');
    const {ctx:scope}=createScope(b.ctx,'s1');
    binding.ctx=scope;
    const input=scope.get('conversation').input.for(scope);
    let calls=0;
    const stop=input.state.subscribe(()=>{calls++;});
    const replacement=createConversationSession({sessionId:'s1',draft:b.draft});
    const unpublish=replacement.publish();
    try {
      const afterSwitch=calls;
      expect(afterSwitch).toBeGreaterThanOrEqual(1);
      replacement.setQueue([{id:'q1',content:[]}]);
      expect(input.state.getSnapshot().queue).toHaveLength(1);
      expect(calls).toBeGreaterThan(afterSwitch);
      stop();
      const stopped=calls;
      replacement.setQueue([]);
      expect(calls).toBe(stopped);
    } finally {unpublish();}
  } finally {await b.dispose();}
});

it('conversation.blocks is the composer-block registry the composer reads; a block refuses quote insertion (input/facade.ts:383-389)',async()=>{
  const b=await bench();
  try {
    const sessions=b.ctx.get('sessions');
    const binding=sessions.binding('s1');
    const {ctx:scope}=createScope(b.ctx,'s1');
    binding.ctx=scope;
    const conversation=scope.get('conversation');
    const input=conversation.input.for(scope);
    const editor=()=>b.target.querySelector('[data-composer-card] [data-composer-input]');
    expect(editor().getAttribute('data-placeholder')).not.toBe('Paused by the host');
    // LiveShare's viewer (viewer-session-plugin.js:140) writes the public registry.
    conversation.blocks.set('s1',{reason:'Paused by the host'});
    await tick();
    expect(editor().getAttribute('data-placeholder')).toBe('Paused by the host');
    expect(input.insertQuote('quoted')).toBe(false);
    expect(get(b.draft).text).toBe('');
    conversation.blocks.set('s1',undefined);
    await tick();
    expect(input.insertQuote('quoted')).toBe(true);
    expect(get(b.draft).text).toBe('> quoted ');
    expect(typeof conversation.blocks.forget).toBe('function');
  } finally {await b.dispose();}
});

it('a facade whose binding was retired refuses its actions, so it cannot write into the replacement generation\'s draft (input/hub.ts:124-142)',async()=>{
  const b=await bench();
  try {
    const sessions=b.ctx.get('sessions');
    const retired=sessions.binding('s1');
    const {ctx:retiredScope}=createScope(b.ctx,'s1');
    retired.ctx=retiredScope;
    const conversation=retiredScope.get('conversation');
    const stale=conversation.input.for(retiredScope);
    await b.sessions.release('s1');
    const replacement=b.sessions.binding('s1');
    const {ctx:scope}=createScope(b.ctx,'s1');
    replacement.ctx=scope;
    const input=conversation.input.for(scope);
    expect(input).not.toBe(stale);
    input.setDraft('Replacement draft');
    stale.setDraft('Stale write');
    expect(stale.insertQuote('stale quote')).toBe(false);
    expect(get(b.draft).text).toBe('Replacement draft');
    expect(()=>conversation.input.for(retiredScope)).toThrow('requires a retained Session scope');
    expect(()=>conversation.input.requestDraftInitialization(retired,{prompt:'x',clearPreviousDraft:true})).toThrow('requires a retained Session binding');
    expect(conversation.input.requestDraftInitialization(replacement,{prompt:'New',whenDraftExists:'replace'})).toBe('applied');
    expect(get(b.draft).text).toBe('New');
  } finally {await b.dispose();}
});

it('an ordinary slot entry that declares a Session-scoped child receives SessionProvider beside renderSlot from the renderer (scoped-slots.tsx:653-660)',async()=>{
  const kitProbe={name:'kit-probe',inject:['slots'],apply(scope){
    scope.fiber.entry={options:{name:'kit-probe/client'}};
    scope.slots.inject('conversation.input.left',()=>scope.slots.register({name:'conversation.input.left',id:'kit-probe',
      children:{'kit-probe.embedded':{kind:'single',scope:'session'}}},KitProbe));
  }};
  const b=await bench({plugins:[kitProbe]});
  try {
    await expect.poll(()=>document.querySelector('[data-kit-probe]')?.getAttribute('data-kit-probe'))
      .toBe(JSON.stringify({renderSlot:'function',SessionProvider:'function'}));
  } finally {await b.dispose();}
});

const PAGE_REQUEST={maxMessages:500,turnWindow:{minMessages:50,minTurns:2}};

it('the Chat view declares conversation.chat.aside and renders its occupant once in the zero-height aside layer (ChatAside.tsx, apply.ts:266)',async()=>{
  let renders=0;
  const AsideProbe=(anchor,props)=>{renders++;const node=document.createElement('section');node.dataset.asideProbe=JSON.stringify(Object.keys(props));anchor.before(node);};
  const occupant={name:'aside-probe',inject:['slots'],apply(scope){
    scope.fiber.entry={options:{name:'aside-probe/client'}};
    scope.slots.inject('conversation.chat.aside',()=>scope.slots.register({name:'conversation.chat.aside',id:'aside-probe'},AsideProbe));
  }};
  const b=await childBench({plugins:[sidechat,occupant],rows:{'child-1':{parentId:'parent-1',origin:'side'}},surfaces:{'parent-1':'w-parent'},
    records:{},remoteHistory:{'child-1':{records:completedTurn(1,1,{prompt:'Aside question',reply:'Aside answer'})}}});
  try {
    const content=document.querySelector('[data-conversation-content]');
    await expect.poll(()=>content.textContent).toContain('Aside answer');
    const layer=content.querySelector('[data-chat-aside]');
    expect(layer.className).toMatch(/asideSlot/);
    expect(slot('conversation.chat.aside',layer).getAttribute('data-plugin')).toBe('aside-probe');
    expect(layer.querySelectorAll('[data-aside-probe]')).toHaveLength(1);
    // Transcript updates do not re-render the layer's occupant.
    expect(renders).toBe(1);
  } finally {await b.dispose();}
});

it('every Markdown fence in the Chat flow renders through the conversation.chat.markdown.fence Slot keyed by its language (ChatView.tsx:116-122, fence/register.ts)',async()=>{
  // A layer that renders nothing, as ui-action-cards registers HiddenCardBlock for `action-card` fences.
  const hidden={name:'fence-probe',inject:['slots'],apply(scope){
    scope.fiber.entry={options:{name:'fence-probe/client'}};
    scope.slots.inject('conversation.chat.markdown.fence',()=>scope.slots.register({name:'conversation.chat.markdown.fence',
      key:'action-card',id:'fence-probe/block'},HiddenCardBlock));
  }};
  const reply=['Before','```action-card','{"card":"hidden-json"}','```','```python','print("plain code")','```',
    '```diff','-removed line','+added line','```','```math','x^2','```','After'].join('\n');
  const b=await childBench({plugins:[sidechat,hidden],rows:{'child-1':{parentId:'parent-1',origin:'side'}},surfaces:{'parent-1':'w-parent'},
    records:{},remoteHistory:{'child-1':{records:completedTurn(1,1,{prompt:'Fence question',reply})}}});
  try {
    const content=document.querySelector('[data-conversation-content]');
    await expect.poll(()=>content.textContent).toContain('After');
    const fences=[...content.querySelectorAll('[data-slot="conversation.chat.markdown.fence"]')];
    expect(fences).toHaveLength(4);
    // The `action-card` layer hides its block; a language without a layer renders the plain code block.
    expect(content.textContent).not.toContain('hidden-json');
    expect(fences[0].getAttribute('data-plugin')).toBe('fence-probe');
    expect(fences[1].textContent).toContain('print("plain code")');
    expect(fences[1].getAttribute('data-plugin')).toBe(chat.name);
    // Chat's own layers: diff rows for `diff`, display math once the document settles.
    expect(fences[2].getAttribute('data-plugin')).toBe(chat.name);
    expect(fences[1].querySelector('[class*="diffLine"]')).toBeNull();
    expect(fences[2].querySelectorAll('[class*="diffLine"]')).toHaveLength(2);
    expect(fences[3].querySelector('.katex, math')).toBeTruthy();
  } finally {await b.dispose();}
});

it('a Tool call renders its tool-call Chat node through the conversation.chat.node seat keyed tool-call (ui-tool ToolCallTree), not the raw disclosure',async()=>{
  const args='{"path":"notes.txt"}';
  const records=[at(1,'turn/start',{turn:1}),
    at(2,'user/message',{id:'u1',source:{kind:'user'},content:[{type:'text',text:'Read it'}]},{surfaceOp:'append'}),
    at(3,'step/start',{turn:1,step:1}),
    at(4,'assistant/message',{turn:1,step:1,stream:[],message:{role:'assistant',id:'a1',source:{kind:'model',provider:'fixture',model:'model'},
      content:[{type:'text',text:'Looking'},{type:'tool-call',id:'c1',name:'read',arguments:args}]}},{surfaceOp:'append'}),
    at(5,'tool/call',{callId:'c1',name:'read',arguments:args,turn:1,step:1}),
    at(6,'tool/result',{message:{role:'tool',source:{kind:'tool',callId:'c1',name:'read'},content:[{type:'text',text:'file body'}]}},{surfaceOp:'append'}),
    at(7,'step/end',{turn:1,step:1}),at(8,'turn/end',{turn:1,reason:{kind:'completed'}})];
  const b=await childBench({plugins:[sidechat,toolPlugin],rows:{'child-1':{parentId:'parent-1',origin:'side'}},surfaces:{'parent-1':'w-parent'},
    records:{},remoteHistory:{'child-1':{records}}});
  try {
    const content=document.querySelector('[data-conversation-content]');
    await expect.poll(()=>content.textContent).toContain('Looking');
    const seat=()=>content.querySelector('[data-slot="conversation.chat.node"][data-plugin="'+toolPlugin.name+'"]');
    await expect.poll(()=>seat()).toBeTruthy();
    // The Tool tree dispatches the read call to its keyed atomic view.
    expect(seat().querySelector('[data-slot="tool.call.toolview"]')).toBeTruthy();
    expect(seat().textContent).toContain('notes.txt');
    expect(content.querySelector('details > summary')?.textContent).not.toBe('read');
  } finally {await b.dispose();}
});

it('a Tool call whose assistant message lies before the history window still gets its tool-call row, in a known Turn too (tool.ts:325)',async()=>{
  const args='{"path":"notes.txt"}';
  const records=[at(4,'turn/start',{turn:1}),at(5,'tool/call',{callId:'c9',name:'read',arguments:args,turn:1,step:1}),
    at(6,'tool/result',{message:{role:'tool',source:{kind:'tool',callId:'c9',name:'read'},content:[{type:'text',text:'body'}]}},{surfaceOp:'append'}),
    at(7,'step/end',{turn:1,step:1}),at(8,'turn/end',{turn:1,reason:{kind:'completed'}})];
  const b=await childBench({plugins:[sidechat,toolPlugin],rows:{'child-1':{parentId:'parent-1',origin:'side'}},surfaces:{'parent-1':'w-parent'},
    records:{},remoteHistory:{'child-1':{records}}});
  try {
    const content=document.querySelector('[data-conversation-content]');
    const seat=()=>content.querySelector('[data-slot="conversation.chat.node"][data-plugin="'+toolPlugin.name+'"]');
    await expect.poll(()=>seat()).toBeTruthy();
    expect(seat().closest('article').dataset.seq).toBe('5');
    expect(seat().textContent).toContain('notes.txt');
  } finally {await b.dispose();}
});

it('sent user text renders through the production conversation.user.text Factory and its keyed node Slot (UserContent.tsx:48, UserText.tsx)',async()=>{
  // A user-text rule and its node renderer, as ui-reference / ui-skill register theirs.
  const probe={name:'text-probe',inject:['slots','uiConversation'],apply(scope){
    scope.fiber.entry={options:{name:'text-probe/client'}};
    scope.effect(()=>scope.uiConversation.userText.register({id:'zap',order:10,match(text,from){
      const at=text.indexOf('ZAP',from);
      return at<0?undefined:{id:'zap',start:at,end:at+3,data:{}};
    }}),'probe rule');
    scope.slots.inject('conversation.user.text.node',()=>scope.slots.register({name:'conversation.user.text.node',key:'zap',priority:100},TextNodeProbe));
  }};
  const records=completedTurn(1,1,{prompt:'say ZAP  now',reply:'Done'});
  const b=await childBench({plugins:[sidechat,probe],rows:{'child-1':{parentId:'parent-1',origin:'side'}},surfaces:{'parent-1':'w-parent'},
    records:{},remoteHistory:{'child-1':{records}}});
  try {
    const content=document.querySelector('[data-conversation-content]');
    await expect.poll(()=>content.textContent).toContain('Done');
    const row=content.querySelector('article[data-chat-flow-kind="user"]');
    const mark=row.querySelector('[data-slot="conversation.user.text.node"] [data-text-probe="zap"]');
    expect(mark?.textContent).toBe('ZAP');
    // A durable user message is interactive text; the plain runs come from the Factory's 'text' renderer.
    expect(mark.dataset.interactive).toBe('true');
    expect(row.querySelector('[data-slot-factory="conversation.user.text"], [data-slot="conversation.user.text.node"][data-plugin="'+conversation.name+'"]')).toBeTruthy();
    expect(row.textContent).toContain('say ZAP');
  } finally {await b.dispose();}
});

it('an embedded side child gets its own transcript and draft: it reads session/follow by its session address and sends its own message',async()=>{
  const b=await childBench({rows:{'child-1':{parentId:'parent-1',origin:'side'}},surfaces:{'parent-1':'w-parent','other-1':'w-other'},
    records:{},remoteHistory:{'child-1':{records:completedTurn(1,1,{prompt:'Child question',reply:'Child answer'})}}});
  try {
    const content=document.querySelector('[data-conversation-content]');
    expect(content.getAttribute('data-conversation-session')).toBe('child-1');
    // The Chat view renders the child's own transcript through the plugin-owned shared object. A side child has no
    // Workspace history the desktop Host opens (open_session_history refuses origin Sessions): its window is the
    // session/follow opening snapshot for {kind:'session'}, with the assistant stream (transport.ts follow).
    await expect.poll(()=>content.textContent).toContain('Child answer');
    expect(content.textContent).toContain('Child question');
    expect(b.history.opens).toEqual([]);
    expect(b.remote.follows).toEqual([{address:{kind:'session',sessionId:'child-1'},activate:true,assistantStream:true,...PAGE_REQUEST}]);
    const view=slot('conversation.view',content);
    expect(view.querySelector('[data-plugin="'+chat.name+'"]')).toBeTruthy();
    // The composer edits and sends the child's draft through session/prompt.
    expect(content.querySelectorAll('[data-composer-card]').length).toBe(1);
    const textarea=content.querySelector('[data-composer-card] [data-composer-input]');
    expect(textarea.getAttribute('contenteditable')).toBe('true');
    typeIn(textarea,'Child follow-up');
    flushSync(()=>textarea.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true,cancelable:true})));
    await tick();
    expect(b.prompts.map(request=>[request.sessionId,request.content])).toEqual([['child-1',[{type:'text',text:'Child follow-up'}]]]);
    expect(b.subagentPrompts).toEqual([]);
    await expect.poll(()=>textOf(textarea)).toBe('');
  } finally {await b.dispose();}
});

it('an ordinary Session two Workspaces list opens under the FIRST such Workspace, before any creator (tree.ts:545)',async()=>{
  const b=await childBench({rows:{'child-1':{parentId:'parent-1'}},surfaces:{'parent-1':'w-parent'},
    workspaces:[{workspaceId:'w-first',sessionIds:['x','child-1']},{workspaceId:'w-second',sessionIds:['child-1']}],
    records:{'child-1':{workspace:'w-first',records:completedTurn(1,1,{prompt:'Listed question',reply:'Listed answer'})}},
    remoteHistory:{'child-1':{records:completedTurn(1,1,{prompt:'Listed question',reply:'Listed answer'})}}});
  try {
    await expect.poll(()=>document.querySelector('[data-conversation-content]').textContent).toContain('Listed answer');
    // The Workspace lease still opens (documents, images, Turn outline); the window is the Session's own follow.
    expect(b.history.opens).toEqual([{workspaceId:'w-first',sessionId:'child-1'}]);
    expect(b.remote.follows.map(request=>request.address)).toEqual([{kind:'session',sessionId:'child-1'}]);
  } finally {await b.dispose();}
});

it('a subagent child reads session/follow and session/page by its subagent address, streams its live step, and continues through subagents.prompt',async()=>{
  const frames=[
    {type:'assistant-stream',frame:{revision:1,type:'start',attemptId:'att-1',startedAfterSeq:7,turn:2,step:1}},
    {type:'assistant-stream',frame:{revision:2,type:'chunk',attemptId:'att-1',index:0,time:1700000000500,
      chunk:{type:'block-start',index:0,blockType:'text'}}},
    {type:'assistant-stream',frame:{revision:3,type:'chunk',attemptId:'att-1',index:1,time:1700000000600,
      chunk:{type:'text-delta',index:0,text:'Child is streaming'}}},
  ];
  const b=await childBench({rows:{'child-1':{parentId:'mid-1',origin:'subagent'}},records:{},
    projectionsBySession:{'mid-1':{values:{subagentCatalog:[{id:'child-1',mode:'continuable',label:'Helper'}]}}},
    remoteHistory:{'child-1':{records:[...completedTurn(2,5,{prompt:'Second question',reply:'Second answer'}).slice(0,3)],
      older:completedTurn(1,1,{prompt:'First question',reply:'First answer'}).slice(0,4),frames}}});
  try {
    const content=document.querySelector('[data-conversation-content]');
    const address={kind:'subagent',parentSessionId:'mid-1',childSessionId:'child-1',mode:'continuable'};
    await expect.poll(()=>b.remote.follows.length).toBe(1);
    expect(b.remote.follows[0]).toEqual({address,activate:true,assistantStream:true,...PAGE_REQUEST});
    expect(b.history.opens).toEqual([]);
    // The live step is the Chat projection's running 'assistant-step' node, fed by the assistant stream's chunks.
    await expect.poll(()=>content.textContent).toContain('Child is streaming');
    expect(content.querySelector('article[aria-busy="true"]')?.getAttribute('data-turn')).toBe('2');
    // Older history is a session/page read by the same address, before the window's first seq.
    const older=[...content.querySelectorAll('button')].find(button=>button.textContent==='Load earlier');
    expect(older).toBeTruthy();
    flushSync(()=>older.click());
    await expect.poll(()=>content.textContent).toContain('First question');
    expect(b.remote.pages).toEqual([{address,throughSeq:7,beforeSeq:5,...PAGE_REQUEST}]);
    // A continuation goes to subagents.prompt by child id (session.ts:292-311).
    const textarea=content.querySelector('[data-composer-card] [data-composer-input]');
    typeIn(textarea,'Keep going');
    flushSync(()=>textarea.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true,cancelable:true})));
    await expect.poll(()=>b.subagentPrompts.length).toBe(1);
    expect(b.subagentPrompts[0]).toMatchObject({childSessionId:'child-1',delivery:'queue',content:[{type:'text',text:'Keep going'}]});
    expect(typeof b.subagentPrompts[0].requestId).toBe('string');
    expect(b.prompts).toEqual([]);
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
  const b=await childBench({rows:{'child-1':{parentId:'parent-1',origin:'side'}},surfaces:{'parent-1':'w-parent'},
    records:{},remoteHistory:{'child-1':{records:[]}}});
  try {
    const textarea=document.querySelector('[data-conversation-content] [data-composer-card] [data-composer-input]');
    typeIn(textarea,'unsent child text');
    // WorkspaceSessions' pool (a separate pool, as the desktop surface creates it) asks for the same Session.
    const desktop=createDraftPool({uploads:()=>undefined,prompt:()=>new Promise(()=>{}),cancel:async()=>({ok:true})});
    const draft=desktop.forSession('child-1');
    expect(get(draft).text).toBe('unsent child text');
    flushSync(()=>draft.setText('edited on the desktop'));
    await tick();
    expect(textOf(textarea)).toBe('edited on the desktop');
    // The desktop surface closing leaves the plugin's draft working.
    desktop.dispose();
    typeIn(textarea,'still the same draft');
    expect(textOf(textarea)).toBe('still the same draft');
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

it('the empty editor offers its placeholder chain the Session only while the bar is editable (InputBar.tsx:500)',async()=>{
  const guidance={name:'placeholder-probe',inject:['slots'],apply(scope){
    scope.fiber.entry={options:{name:'placeholder-probe/client'}};
    // A chain occupant is elected through its select (as ApprovalPanel is for conversation.composer).
    scope.slots.inject('conversation.input.placeholder',()=>scope.slots.register({name:'conversation.input.placeholder',
      priority:1,select:owner=>owner},PlaceholderProbe));
  }};
  const b=await bench({plugins:[guidance]});
  try {
    const placeholder=()=>document.querySelector('[data-composer-card] [data-composer-placeholder]');
    await expect.poll(()=>placeholder()?.querySelector('[data-placeholder-probe]')).toBeTruthy();
    // A blocked bar is not editable: the chain is not offered the Session and the block's text shows.
    b.ctx.get('conversation').blocks.set('s1',{reason:'Paused by the host'});
    await tick();
    expect(placeholder().querySelector('[data-placeholder-probe]')).toBeNull();
    expect(placeholder().textContent).toContain('Paused by the host');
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

// The 'turn-tail' node owner props as SessionTranscript passes them: the projected node (in its Turn) and the Chat
// snapshot the node reads its Turn facts from.
const TAIL_DATA={turn:1,seq:10,time:Date.UTC(2026,0,2,3,5),branchUnavailable:false,
  closing:{blocks:[{kind:'text',text:'Answer'}],time:Date.UTC(2026,0,2,3,4),finalNode:{seq:8,messageId:'msg-1'}}};
const TAIL_TURN={turn:1,status:'closed',end:{seq:10}};
const TAIL_CHAT={nodes:new Map([['step',{kind:'assistant-step',anchorSeq:8,data:{blocks:[{kind:'text',text:'Answer'}]}}],
  ['tail',{kind:'turn-tail',anchorSeq:10}]]),locations:{getTurn:()=>['step','tail']},timeline:{turnOrder:[1]}};
const TAIL={node:{kind:'turn-tail',key:'tail',location:{kind:'turn',turn:TAIL_TURN},data:TAIL_DATA},
  useChat:select=>select(TAIL_CHAT),useTurnData:()=>undefined};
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

it('registers the main \'conversation\' panel: main.conversation renders the headers and the content Factory for the main Session',async()=>{
  const b=await bench({mode:'main',main:'s1',prepublish:false,rows:{'s1':{displayTitle:'Main session'}},surfaces:{}});
  try {
    const panel=document.querySelector('[data-slot="main"]');
    expect(panel.querySelector('[data-plugin="'+conversation.name+'"]') ?? panel).toBeTruthy();
    const root=panel.querySelector('[data-slot="main.conversation"] [data-phase]');
    expect(root.getAttribute('data-phase')).toBe('active');
    const header=root.querySelector('header');
    expect(header.querySelector('[data-conversation-header-leading]')).toBeTruthy();
    expect(header.querySelector('nav').textContent).toBe('Main session');
    expect(header.querySelector('[data-conversation-header-corner]')).toBeTruthy();
    const content=root.querySelector('[data-slot-factory="conversation.content"] [data-conversation-content]');
    expect(content.getAttribute('data-conversation-session')).toBe('s1');
    expect(document.querySelectorAll('[data-composer-card]').length).toBe(1);
    // One registered View: no tab row.
    expect(header.querySelector('[data-conversation-tabs]')).toBeNull();
  } finally {await b.dispose();}
});

it('view selection: header tabs select registered Views, openView validates the View and focus, a stale selection falls back to Chat',async()=>{
  let release;
  const probe={name:'view-probe',inject:['slots'],apply(scope){
    scope.fiber.entry={options:{name:'view-probe/client'}};
    // A contributor registers its definition through `uiConversation.views.register`, as ui-trajectory does.
    scope.effect(()=>{
      const disposers=[];
      const uiConversation={views:conversationViewsFace(dispose=>disposers.push(dispose))};
      uiConversation.views.register({target:'probe-view',accepts:['tool-call']});
      return ()=>{for(const dispose of disposers) dispose();};
    });
    scope.slots.inject('conversation.view',()=>{
      const dispose=scope.slots.register({name:'conversation.view',id:'probe-view',order:10,label:()=>'Probe view'},ViewProbe);
      release=dispose;
      return dispose;
    });
  }};
  const b=await bench({mode:'main',main:'s1',prepublish:false,plugins:[probe],rows:{'s1':{displayTitle:'Main session'}}});
  try {
    const tabs=()=>[...document.querySelectorAll('[data-conversation-tabs] [role="tab"]')];
    expect(tabs().map(tab=>[tab.textContent,tab.getAttribute('aria-selected')])).toEqual([['Chat','true'],['Probe view','false']]);
    expect(document.querySelector('[data-view-probe]')).toBeNull();
    flushSync(()=>tabs()[1].click());
    await tick();
    const view=()=>document.querySelector('[data-view-probe]');
    expect(tabs()[1].getAttribute('aria-selected')).toBe('true');
    expect(view().getAttribute('data-request')).toBe('null');
    // The transcript is not on screen; the probe's definition accepts 'tool-call', so it is the call inspection target.
    expect(view().getAttribute('data-inspect')).toBe('function,undefined');
    const press=async name=>{flushSync(()=>view().querySelector('[data-open="'+name+'"]').click());await tick();};
    for(const ignored of ['unknown','no-kind','unaccepted']) {
      await press(ignored);
      expect(view().getAttribute('data-request')).toBe('null');
    }
    await press('ok');
    expect(JSON.parse(view().getAttribute('data-request'))).toEqual({view:'probe-view',focus:{kind:'tool-call',callId:'c1'}});
    await press('complete');
    expect(view().getAttribute('data-request')).toBe('null');
    // The selected View leaves: the selection names no registered View and Chat shows again.
    release();
    await tick(20);
    expect(document.querySelector('[data-view-probe]')).toBeNull();
    expect(document.querySelector('[data-conversation-tabs]')).toBeNull();
    expect(document.querySelector('[data-slot="conversation.view"] [data-plugin="'+chat.name+'"]')).toBeTruthy();
  } finally {await b.dispose();}
});

it('the main occurrence renders the width handles; with a views-actions entry the header folds Views into the More menu',async()=>{
  const probe={name:'views-more-probe',inject:['slots'],apply(scope){
    scope.fiber.entry={options:{name:'views-more-probe/client'}};
    for(const [id,order] of [['alpha',10],['beta',20]]) scope.slots.inject('conversation.view',()=>scope.slots.register({name:'conversation.view',
      id,order,label:()=>id.toUpperCase()},ViewProbe));
    scope.slots.inject('conversation.session.header.views.actions',()=>scope.slots.register({name:'conversation.session.header.views.actions',id:'pins',
      inject:()=>({label:'views-actions',keys:['entries']})},Probe));
  }};
  const b=await bench({mode:'main',main:'s1',prepublish:false,plugins:[probe],rows:{'s1':{displayTitle:'Main session'}}});
  try {
    const content=document.querySelector('[data-slot-factory="conversation.content"] [data-conversation-content]');
    expect([...content.querySelectorAll('[data-width-handle]')].map(handle=>handle.getAttribute('data-side'))).toEqual(['left','right']);
    const more=document.querySelector('[data-views-more]');
    expect(more.getAttribute('aria-label')).toBe('More conversation views');
    expect(more.getAttribute('aria-expanded')).toBe('false');
    flushSync(()=>more.click());
    await tick();
    expect(more.getAttribute('aria-expanded')).toBe('true');
    // Without a measured width every preferred View stays in the row, so the menu lists none past it.
    const owner=JSON.parse(document.querySelector('[data-entry="views-actions"]').getAttribute('data-owner'));
    expect(owner).toEqual({entries:[]});
  } finally {await b.dispose();}
});
