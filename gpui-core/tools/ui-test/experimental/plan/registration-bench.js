// Shared registration bench for the W3 ports (ui-plan, ui-goal, ui-secret-mask), modelled on
// ui2-core-registration.test.js: a cordis Context with a real SlotRegistry, the product locale and a real UiSession
// (app/src/session-scope) over the original ui-session spec's Session controller bench (session-bench.js), the
// ui-conversation half (app/src/composer/plugin.js) and the ui-chat half (app/src/transcript-reasoning/plugin.js)
// installed as the Loader installs plugins, then the port under test. Remotes are stubs. The root probe
// (plan/root-probe.svelte) stands in for the desktop main area: `content` renders the product `conversation.content`
// Factory (composer, input dock, plan seat), `tail` one Turn tail through the keyed `conversation.chat.node` slot,
// `userText` the `conversation.user.text` Factory.
import {flushSync} from 'svelte';
import {writable} from 'svelte/store';
import RootOutlet from '../../../../app/src/RootOutlet.svelte';
import {mountComponent} from '../../mount.svelte.js';
import {Context} from '../../../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {installProductLocale} from '../../../../app/src/product-locale.js';
import {apply as sessionApply} from '../../../../app/src/session-scope/index.js';
import {scopeOf} from '../../../../app/src/client-modules/packages/api/session-controller/src/client/scope.js';
import {createConversationSession} from '../../../../app/src/composer/conversation-session.js';
import {createDocumentPortal} from '../../../../app/src/renderer-host.js';
import * as conversation from '../../../../app/src/composer/plugin.js';
import * as chat from '../../../../app/src/transcript-reasoning/plugin.js';
import {stubConfigForm} from '../../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/config-form.ts';
import {createSessionsBench,roots,sessionId} from '../session-bench.js';
import RootProbe from './root-probe.svelte';

export {roots};
export const tick=async(n=10)=>{for(let i=0;i<n;i++){await new Promise(r=>setTimeout(r));flushSync();}};
export const slot=(name,root=document)=>root.querySelector(`[data-slot="${name}"]`);

/** Install a plugin module the way the Loader names it (the registry reads the module id from the fiber entry). */
export function install(ctx,module,services) {
  return ctx.plugin({name:module.name,inject:services??module.inject,apply(plugin){
    plugin.fiber.entry={options:{name:module.name+'/client'}};
    return module.apply(plugin);
  }});
}

function draftStore() {
  const store=writable({text:'',attachments:[],uploads:{},sending:false,stopping:false,error:''});
  return Object.assign(store,{setText:text=>store.update(v=>({...v,text})),add(){},remove(){},retry(){},send(){},stop(){}});
}

/**
 * @param options.plugins - modules installed after the conversation and chat halves.
 * @param options.remote - extra `remote` namespaces, also provided as `remote.<name>`.
 * @param options.extra - (ctx) => void, run before the registry is built.
 * @param options.mode - root probe mode; options.children - root children; options.owner - probe owner data;
 * options.main - declare the layout's 'main' slot (the conversation group); off when the probe declares
 * `conversation.chat.node` itself, as the transcript host does without the main area.
 */
export async function bench({plugins=[],remote={},extra,mode='content',children={},owner={},main=true}={}) {
  const ctx=new Context();
  const sessions=createSessionsBench(ctx);
  sessions.sessions.scopeOf=scopeOf;
  // ClientSessions.using (app/src/session-controller/sessions/service.js:225-233) over the bench's reference: retain,
  // await readiness, run, release.
  // ClientSessions.subagentAddress (service.js:260): top-level bench Sessions have no subagent address.
  sessions.sessions.subagentAddress=()=>undefined;
  sessions.sessions.using=async(target,_options,operation)=>{
    const reference=sessions.reference(sessions.resolveBinding(target));
    try {await reference.ready;return await operation(reference);} finally {reference.release();}
  };
  ctx.provide('sessions',sessions.sessions);
  ctx.provide('remoteAccess',{source:()=>({getSnapshot:()=>true,subscribe:()=>()=>{}})});
  const listeners=new Map();
  ctx.provide('remote',{$mount:async()=>async()=>{},
    $on:(name,listener)=>{listeners.set(name,[...(listeners.get(name)??[]),listener]);return ()=>{};},
    $stream:()=>({async *[Symbol.asyncIterator](){},dispose:async()=>{}}),
    session:{modelCatalog:()=>new Promise(()=>{}),selectModel:async()=>({ok:true}),cancel:async()=>({ok:true}),
      prompt:async()=>({ok:true,value:{accepted:true}})},...remote});
  for(const [key,value] of Object.entries(remote)) ctx.provide('remote.'+key,value);
  ctx.provide('configForms',{get:()=>stubConfigForm().scope});
  extra?.(ctx);
  const slots=new SlotRegistry(ctx);
  const locale=installProductLocale(ctx,{languages:['en']});
  slots.installLocale(locale);
  sessionApply(ctx);
  // ui-session-status's `sessionStatus` root hook over the UiSession's pending interactions (status.ts:174-192), as
  // ui2-core-registration.test.js provides it.
  let pending,status;
  const sessionStatus={getSnapshot:()=>{
    const next=ctx.uiSession.pendingInteractions.getSnapshot();
    if(next!==pending){pending=next;status=new Map([...next].map(([id,value])=>[id,{pendingInteraction:value}]));}
    return status;
  },subscribe:listener=>ctx.uiSession.pendingInteractions.subscribe(listener)};
  slots.provideRoot({hooks:{sessionStatus},keyedHooks:{},props:{useDocumentPortal:()=>createDocumentPortal(document)}});
  const binding=sessions.binding(sessionId('s1'));
  sessions.setMainView(binding.sessionId,1);
  const shared=createConversationSession({sessionId:'s1',draft:draftStore()});
  const unpublish=shared.publish();
  await install(ctx,conversation).await?.();
  await install(ctx,chat).await?.();
  const fibers=[];
  for(const plugin of plugins) {const fiber=install(ctx,plugin);fibers.push(fiber);await fiber.await?.();}
  // The layout root declares 'main' (shell-views/layout-plugin.js:52); the conversation group lives with it.
  slots.register({name:'root',locale:chat.NS,children:{...(main?{main:{kind:'keyed',scope:'root'}}:{}),...children},inject:()=>({mode,...owner})},RootProbe);
  const host=slots.hostFace();
  await tick();
  const target=document.body.appendChild(document.createElement('div'));
  const view=mountComponent(RootOutlet,target,{registry:host,owner:{}});
  await tick(20);
  return {ctx,slots,host,sessions,binding,fibers,listeners,target,dispose:async()=>{
    await view.destroy();unpublish();await ctx.fiber.dispose?.();
    for(const root of roots.splice(0)) await root.fiber.dispose?.();}};
}
