// Registration bench for the W2 packages (input-trigger, commands, model-selection): the product hosts of
// tools/ui-test/experimental/ui2-core-registration.test.js (its `bench`, reduced to the composer) with real plugin
// entries. A cordis Context with a real SlotRegistry, the product locale and a real UiSession (app/src/session-scope)
// over the original ui-session spec's Session controller bench (session-bench.js); the ui-conversation half
// (app/src/composer/plugin.js) and the ui-chat half (app/src/transcript-reasoning/plugin.js) installed as the Loader
// installs plugins, then the plugins under test. The root probe renders the `conversation.content` Factory for the
// main Session as the desktop main area does; the Session's shared conversation object is published with a draft.
// The bench's sessions face gains the ISessions reads the original has and the bench lacks: scope(id) (the binding's
// ctx), sessionOf(ctx) (the Session owning a binding ctx), scopeOf, subagentAddress(id) (no subagent children here)
// and using(id, options, run) (runs with a reference to the retained binding). The root publishes the renderer's
// useDocumentPortal prop, as the desktop renderer does.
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
import {stubConfigForm} from '../../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/config-form.ts';
import RootProbe from '../ui2-core-root-probe.svelte';
import {createDocumentPortal} from '../../../../app/src/renderer-host.js';

export {roots,conversation,chat};
export const tick=async(n=10)=>{for(let i=0;i<n;i++){await new Promise(r=>setTimeout(r));flushSync();}};
function idleStream() {
  let end;
  const ended=new Promise(resolve=>{end=resolve;});
  return {async *[Symbol.asyncIterator](){await ended;},dispose:async()=>{end();}};
}
function draftStore() {
  const store=writable({text:'',attachments:[],uploads:{},sending:false,stopping:false,error:''});
  return Object.assign(store,{setText:text=>store.update(v=>({...v,text})),add(){},remove(){},retry(){},send(){},stop(){}});
}

/** Install a plugin module the way the Loader names it (the registry reads the module id from the fiber entry). */
export function install(ctx,module,name=module.name,services) {
  return ctx.plugin({name,inject:services??module.inject,apply(plugin){
    plugin.fiber.entry={options:{name:name+'/client'}};
    return module.apply(plugin);
  }});
}

/**
 * @param plugins - [[module, name]] installed after the conversation and chat halves, in order.
 * @param remote - extra namespaces of the `remote` service (merged over the composer's session stubs).
 * @param extra - (ctx) => void: services provided before the SlotRegistry.
 */
export async function bench({plugins=[],remote:remoteExtra={},extra,main='s1',composer}={}) {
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
  const {session:sessionExtra,...namespaces}=remoteExtra;
  ctx.provide('remote',{$mount:async()=>async()=>{},$on:()=>()=>{},$stream:()=>idleStream(),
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
  // The renderer's root prop (renderer-host.js): a Slot's document portal into this document.
  slots.provideRoot({hooks:{},keyedHooks:{},props:{useDocumentPortal:()=>createDocumentPortal(document)}});
  const binding=sessions.binding(sessionId(main));
  sessions.setMainView(binding.sessionId,1);
  const draft=draftStore();
  const shared=createConversationSession({sessionId:main,draft,...composer});
  const unpublish=shared.publish();
  await install(ctx,conversation).await?.();
  await install(ctx,chat).await?.();
  for(const [module,name] of plugins) await install(ctx,module,name).await?.();
  slots.register({name:'root',locale:chat.NS,children:{main:{kind:'keyed',scope:'root'}},inject:()=>({mode:'content'})},RootProbe);
  const host=slots.hostFace();
  await tick();
  const target=document.body.appendChild(document.createElement('div'));
  const view=mountComponent(RootOutlet,target,{registry:host,owner:{}});
  await tick(20);
  return {ctx,host,slots,sessions,binding,shared,draft,target,dispose:async()=>{
    await view.destroy();unpublish();await ctx.fiber.dispose?.();}};
}

export const slot=(name,root=document)=>root.querySelector(`[data-slot="${name}"]`);
/** A plugin's occupants of a slot: the single outlet itself, or its list items. */
export const pluginItems=(name,module)=>[...document.querySelectorAll(`[data-slot="${name}"][data-plugin="${module}"], [data-slot="${name}"] > [data-plugin="${module}"]`)];
