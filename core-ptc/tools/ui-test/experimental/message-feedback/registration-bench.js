// Registration bench shared by the W4 registration tests (permission-presets, message-feedback, reference, skill):
// input-trigger/registration-bench.js (W2's reduction of the ui2-core registration bench: real SlotRegistry, product
// locale, real UiSession over session-bench.js, the composer and chat halves installed as the Loader installs them)
// with the root owner of ui2-core-registration.test.js: `mode` 'content' renders the `conversation.content` Factory
// (composer), 'chat' renders one assistant step and one Turn tail through the keyed `conversation.chat.node` slot;
// `root` replaces the root probe (with `children` declared on the root, as a host entry declares them).
import {flushSync} from 'svelte';
import {writable} from 'svelte/store';
import RootOutlet from '../../../../app/src/RootOutlet.svelte';
import {mountComponent} from '../../mount.svelte.js';
import {Context} from '../../../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {installProductLocale} from '../../../../app/src/product-locale.js';
import {apply as sessionApply} from '../../../../app/src/session-scope/index.js';
import {scopeOf} from '../../../../app/src/client-modules/packages/api/session-controller/src/client/scope.js';
import {createSessionsBench,roots,sessionId} from '../session-bench.js';
import {createConversationSession} from '../../../../app/src/composer/conversation-session.js';
import * as conversation from '../../../../app/src/composer/plugin.js';
import * as chat from '../../../../app/src/transcript-reasoning/plugin.js';
import {install,pluginItems,slot,tick} from '../input-trigger/registration-bench.js';
import {stubConfigForm} from '../../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/config-form.ts';
import RootProbe from '../ui2-core-root-probe.svelte';

export {roots,conversation,chat,install,pluginItems,slot,tick};
function idleStream() {
  let end;
  const ended=new Promise(resolve=>{end=resolve;});
  return {async *[Symbol.asyncIterator](){await ended;},dispose:async()=>{end();}};
}
function draftStore() {
  const store=writable({text:'',attachments:[],uploads:{},sending:false,stopping:false,error:''});
  return Object.assign(store,{setText:text=>store.update(v=>({...v,text})),add(){},remove(){},retry(){},send(){},stop(){}});
}

// The 'turn-tail' node owner props as SessionTranscript passes them (ui2-core-registration.test.js TAIL): the closing
// message is 'msg-1'.
const TAIL_DATA={turn:1,seq:10,time:Date.UTC(2026,0,2,3,5),branchUnavailable:false,
  closing:{blocks:[{kind:'text',text:'Answer'}],time:Date.UTC(2026,0,2,3,4),finalNode:{seq:8,messageId:'msg-1'}}};
const TAIL_TURN={turn:1,status:'closed',end:{seq:10}};
const TAIL_CHAT={nodes:new Map([['step',{kind:'assistant-step',anchorSeq:8,data:{blocks:[{kind:'text',text:'Answer'}]}}],
  ['tail',{kind:'turn-tail',anchorSeq:10}]]),locations:{getTurn:()=>['step','tail']},timeline:{turnOrder:[1]}};
export const TAIL={node:{kind:'turn-tail',key:'tail',location:{kind:'turn',turn:TAIL_TURN},data:TAIL_DATA},
  useChat:select=>select(TAIL_CHAT),useTurnData:()=>undefined};
export const chatChildren={'conversation.chat.node':{kind:'keyed',scope:'session'}};

/**
 * @param plugins - [[module, name]] installed after the conversation and chat halves, in order.
 * @param remote - namespaces of the `remote` service (each also provided as `remote.<name>`); `$host` and `session`
 *   merge over the bench's.
 * @param extra - (ctx) => void: services provided before the SlotRegistry.
 */
export async function bench({plugins=[],remote:remoteExtra={},extra,main='s1',mode='content',tail,children={},root,rootInject,
  withConversation=true,draft:draftOption,composer}={}) {
  const ctx=new Context();
  const sessions=createSessionsBench(ctx);
  sessions.sessions.scopeOf=scopeOf;
  sessions.sessions.scope=id=>sessions.resolveBinding(id)?.ctx;
  sessions.sessions.sessionOf=scopeCtx=>{
    for(const id of sessions.list.getSnapshot().ids) {
      const binding=sessions.resolveBinding(id);
      if(binding?.ctx===scopeCtx) return binding.session;
    }
    return undefined;
  };
  sessions.sessions.subagentAddress=()=>undefined;
  sessions.sessions.using=async(id,_options,run)=>run({sessionId:id,binding:sessions.resolveBinding(id)});
  ctx.provide('sessions',sessions.sessions);
  ctx.provide('remoteAccess',{source:()=>({getSnapshot:()=>true,subscribe:()=>()=>{}})});
  const {session:sessionExtra,$host,...namespaces}=remoteExtra;
  const listeners=new Map();
  ctx.provide('remote',{$host:$host ?? {home:'/home/me',isLoopback:true},$mount:async()=>async()=>{},
    $on:(name,listener)=>{listeners.set(name,[...(listeners.get(name) ?? []),listener]);return ()=>{};},$stream:()=>idleStream(),
    session:{modelCatalog:()=>new Promise(()=>{}),selectModel:async()=>({ok:true}),cancel:async()=>({ok:true}),
      prompt:async()=>({ok:true,value:{accepted:true}}),follow:()=>idleStream(),page:async()=>({ok:true,value:{items:[]}}),
      ...sessionExtra},...namespaces});
  for(const [key,value] of Object.entries(namespaces)) ctx.provide('remote.'+key,value);
  ctx.provide('configForms',{get:()=>stubConfigForm().scope});
  extra?.(ctx);
  const slots=new SlotRegistry(ctx);
  const locale=installProductLocale(ctx,{languages:['en']});
  slots.installLocale(locale);
  sessionApply(ctx);
  slots.provideRoot({hooks:{},keyedHooks:{},props:{}});
  const binding=sessions.binding(sessionId(main));
  sessions.setMainView(binding.sessionId,1);
  // `draft`: the Session's draft store (a product draft-pool draft to exercise the input machine); a plain text store
  // by default.
  const draft=draftOption ?? draftStore();
  const shared=createConversationSession({sessionId:main,draft,...(composer===undefined?{}:{composer})});
  const unpublish=shared.publish();
  if(withConversation) await install(ctx,conversation).await?.();
  await install(ctx,chat).await?.();
  for(const [module,name] of plugins) await install(ctx,module,name).await?.();
  slots.register({name:'root',locale:chat.NS,children:{main:{kind:'keyed',scope:'root'},...children},
    inject:rootInject ?? (()=>({mode,tail}))},root ?? RootProbe);
  const host=slots.hostFace();
  await tick();
  const target=document.body.appendChild(document.createElement('div'));
  const view=mountComponent(RootOutlet,target,{registry:host,owner:{}});
  await tick(20);
  /** Fire a Remote event the plugins subscribed to through `remote.$on`. */
  const emit=(name,...args)=>{for(const listener of listeners.get(name) ?? []) listener(...args);};
  return {ctx,host,slots,sessions,binding,shared,draft,target,emit,dispose:async()=>{
    await view.destroy();unpublish();await ctx.fiber.dispose?.();}};
}
