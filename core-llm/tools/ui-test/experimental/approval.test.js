// ui-approval (packages/client/ui-approval @ 841f76d) against the product port in app/src/approval/.
//  1. Replay of tests/ui-approval.client.spec.tsx: the PendingApproval and "approval Remote Event consumer" cases and
//     "package entries" run against app/src/approval/plugin.js with the spec's own service bench (transpiled, imports
//     retargeted). The card-level cases are listed at the end of this file.
//  2. Parity of ApprovalPanel: the ORIGINAL React ApprovalPanel (renderFactorySlot standing in for the original
//     dispatcher's factory anchor around the original ApprovalCard) vs the port rendered by the product slot system:
//     a real SlotRegistry, the real UiSession (app/src/session-scope) over the ui-session spec's Session bench, the
//     product locale and shortcuts services, plugin.js loaded as the '@deepseek-ai/dsh-client-ui-approval' plugin,
//     and a registry entry that declares 'conversation.composer' as a chain child (approval-composer-host.svelte,
//     standing in for ConversationContent). The PendingApproval is published into the UiSession; the chain elects
//     ApprovalPanel through plugin.js's selector.
//  3. End to end over the remote 'approval/request' listener: takeover, answer, delegation, cancellation.
import {afterEach,describe,expect,it,vi} from 'vitest';
import {flushSync} from 'svelte';
import {mountComponent} from '../mount.svelte.js';
import {run,normalize,stableIds,translator,keydown,click,ORIGINAL} from './experimental-ui-kit.js';
import {createSessionsBench,roots,sessionId} from './session-bench.js';
import {ApprovalPanel as OApprovalPanel} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-approval/src/client/ApprovalPanel.tsx';
import {ApprovalCard as OApprovalCard} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-approval/src/client/ApprovalCard.tsx';
import {PendingApproval as OPendingApproval} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-approval/src/client/contract/slots.ts';
import {en,zh} from '../../../app/src/ported/packages/client/ui-approval/src/client/locales.ts';
import {apply,inject} from '../../../app/src/approval/plugin.js';
import ApprovalPanel from '../../../app/src/approval/ApprovalPanel.svelte';
import ApprovalCard from '../../../app/src/approval/ApprovalCard.svelte';
import {PendingApproval} from '../../../app/src/client-modules/packages/client/ui-approval/src/client/contract/slots.js';
import {apply as nodeApply} from '../../../app/src/ported/packages/client/ui-approval/src/index.ts';
import {apply as sessionApply} from '../../../app/src/session-scope/index.js';
import {createScope,scopeOf} from '../../../app/src/client-modules/packages/api/session-controller/src/client/scope.js';
import {Context} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {installProductLocale} from '../../../app/src/product-locale.js';
import Shortcuts from '../../../app/src/ported/packages/client/shortcuts/src/client/index.js';
import RootOutlet from '../../../app/src/RootOutlet.svelte';
import {createDocumentPortal} from '../../../app/src/renderer-host.js';
import ComposerHost from './approval-composer-host.svelte';
import DetailProbe from './approval-detail-probe.svelte';

const {createPortal}=(await import(/* @vite-ignore */ORIGINAL+'packages/client/ui-primitives/node_modules/react-dom/index.js')).default;
const MODULE='@deepseek-ai/dsh-client-ui-approval';
const id=value=>value;

afterEach(async()=>{
  document.body.replaceChildren();
  await Promise.all(roots.splice(0).map(ctx=>ctx.fiber.dispose()));
  vi.useRealTimers();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

// ---- 1. Spec replay: tests/ui-approval.client.spec.tsx ----------------------------------------------------------
// setupPlugin (spec lines 51-123), transpiled; `apply` is plugin.js, `scopeOf`/`createScope` the product scope port.
async function setupPlugin() {
  const ctx=new Context();
  let listener;
  let registration;
  const disposeSlot=vi.fn();
  const disposeLocale=vi.fn();
  const pending=new Map();
  const registerPendingInteraction=vi.fn((_precedence)=>(value,delegate)=>{
    _precedence(value);
    pending.set(value,delegate);
    return ()=>{pending.delete(value);};
  });
  const register=vi.fn((options,component)=>{
    registration={options,component};
    return disposeSlot;
  });
  const injectSlot=vi.fn((_name,mount)=>{
    const dispose=ctx.effect(()=>mount());
    return ()=>{void dispose();};
  });
  ctx.provide('remote',{
    $on:(_event,callback)=>{
      listener=callback;
      return ()=>{};
    },
  });
  ctx.provide('sessions',{scopeOf});
  ctx.provide('uiSession',{registerPendingInteraction});
  ctx.provide('slots',{inject:injectSlot,register,registerFactory:vi.fn()});
  const shortcuts=vi.fn((entry)=>{entry.label();return ()=>{};});
  ctx.provide('shortcuts',{registerFixed:shortcuts});
  ctx.provide('locale',{
    bind:()=>(key)=>key,
    register:vi.fn(()=>disposeLocale),
    resolveText:(reason)=>reason.en,
  });
  const fiber=ctx.plugin({apply});
  await fiber.await();
  if(listener===undefined) throw new Error('approval listener was not registered');
  return {
    ctx,listener,
    pending:{getSnapshot:()=>[...pending.keys()]},
    registerPendingInteraction,disposeSlot,disposeLocale,register,injectSlot,shortcuts,
    async releasePending() {
      const delegates=[...pending.values()];
      pending.clear();
      await Promise.allSettled(delegates.map(delegate=>delegate()));
    },
    registration:()=>{
      if(registration===undefined) throw new Error('approval slot was not registered');
      return registration;
    },
  };
}

describe('PendingApproval (spec lines 137-217, product contract/slots.js)',()=>{
  it('resolves once, removes its abort listener, and ignores later abort cleanup',async()=>{
    const controller=new AbortController();
    const remove=vi.spyOn(controller.signal,'removeEventListener');
    const pending=new PendingApproval(id('s1'),{toolName:'bash',callId:'call-1',reason:'needs access',signal:controller.signal});
    await pending.answer('allowed-once');
    await expect(pending.result).resolves.toBe('allowed-once');
    expect(pending.sessionId).toBe(id('s1'));
    expect(pending.toolName).toBe('bash');
    expect(pending.callId).toBe('call-1');
    expect(pending.reason).toBe('needs access');
    expect(remove).toHaveBeenCalledWith('abort',expect.any(Function));
    expect(()=>{pending.abort(new Error('late'));}).not.toThrow();
    expect(()=>{pending.delegate();}).not.toThrow();
    await expect(pending.answer('rejected')).rejects.toThrow(/already settled/);
  });
  it('rejects with an already-aborted signal reason',async()=>{
    const controller=new AbortController();
    const reason=new Error('host cancelled');
    controller.abort(reason);
    const pending=new PendingApproval(id('s1'),{toolName:'read',signal:controller.signal});
    await expect(pending.result).rejects.toBe(reason);
  });
  it('uses a stable fallback when an abort signal supplies no reason',async()=>{
    const signal={aborted:true,reason:undefined,addEventListener:vi.fn(),removeEventListener:vi.fn()};
    const pending=new PendingApproval(id('s1'),{toolName:'read',signal});
    await expect(pending.result).rejects.toThrow('approval request was aborted');
  });
  it('rejects an unanswered request explicitly without an AbortSignal',async()=>{
    const pending=new PendingApproval(id('s1'),{toolName:'write'});
    const reason=new Error('scope released');
    pending.abort(reason);
    await expect(pending.result).rejects.toBe(reason);
  });
  it('wraps a non-Error answer settlement failure with its cause',async()=>{
    const failure='resolve failed';
    const completion=Promise.withResolvers();
    const withResolvers=vi.spyOn(Promise,'withResolvers').mockImplementationOnce(()=>({
      promise:completion.promise,resolve:()=>{throw failure;},reject:completion.reject,
    }));
    const pending=new PendingApproval(id('s1'),{toolName:'write'});
    withResolvers.mockRestore();
    const settlement=await pending.answer('allowed-once').catch((error)=>error);
    expect(settlement).toBeInstanceOf(Error);
    expect(settlement).toMatchObject({message:'pending approval settlement failed',cause:failure});
    completion.resolve('allowed-once');
    await expect(pending.result).resolves.toBe('allowed-once');
  });
});

describe('approval Remote Event consumer (spec lines 219-329, plugin.js)',()=>{
  it('delegates an event that has no Agent scope',async()=>{
    const bench=await setupPlugin();
    const next=vi.fn(()=>Promise.resolve('unavailable'));
    await expect(bench.listener.call(bench.ctx,{toolName:'bash'},next)).resolves.toBe('unavailable');
    expect(next).toHaveBeenCalledOnce();
    expect(bench.pending.getSnapshot()).toEqual([]);
    expect(bench.register).toHaveBeenCalledOnce();
    expect(bench.shortcuts.mock.calls.map(([entry])=>entry.label())).toEqual(['allow','reject']);
  });
  it('publishes one scoped takeover, returns the answer, and keeps stable registrations',async()=>{
    const bench=await setupPlugin();
    const scope=createScope(bench.ctx,id('s1'));
    await scope.fiber.await();
    const controller=new AbortController();
    const next=vi.fn(()=>Promise.resolve('unavailable'));
    const result=bench.listener.call(scope.ctx,{
      toolName:'bash',callId:'call-1',reason:'needs access',
      displayReason:{en:'Display reason',zh:'展示原因'},signal:controller.signal,
    },next);
    const pending=bench.pending.getSnapshot()[0];
    const {options,component}=bench.registration();
    expect(component).toBe(ApprovalPanel);
    expect(pending.displayReason).toEqual({en:'Display reason',zh:'展示原因'});
    expect(options.inject().resolveReason(pending.displayReason)).toBe('Display reason');
    expect(options.select({pendingInteraction:undefined})).toBeNull();
    expect(options.select({pendingInteraction:pending})).toBe(pending);
    expect(pending).toMatchObject({kind:'approval',sessionId:id('s1'),toolName:'bash',callId:'call-1',reason:'needs access'});
    await pending.answer('allowed-once');
    await expect(result).resolves.toBe('allowed-once');
    expect(next).not.toHaveBeenCalled();
    expect(bench.pending.getSnapshot()).toEqual([]);
    expect(bench.register).toHaveBeenCalledOnce();
    expect(bench.disposeSlot).not.toHaveBeenCalled();
    await scope.fiber.dispose();
  });
  it('propagates request cancellation after removing the pending object',async()=>{
    const bench=await setupPlugin();
    const scope=createScope(bench.ctx,id('s1'));
    await scope.fiber.await();
    const controller=new AbortController();
    const reason=new Error('cancelled by host');
    const result=bench.listener.call(scope.ctx,{toolName:'bash',signal:controller.signal},()=>Promise.resolve('unavailable'));
    expect(bench.pending.getSnapshot()).toHaveLength(1);
    controller.abort(reason);
    await expect(result).rejects.toBe(reason);
    expect(bench.pending.getSnapshot()).toEqual([]);
    expect(bench.disposeSlot).not.toHaveBeenCalled();
    await scope.fiber.dispose();
  });
  it('delegates an active request when its interaction domain unloads',async()=>{
    const bench=await setupPlugin();
    const scope=createScope(bench.ctx,id('s1'));
    await scope.fiber.await();
    const next=vi.fn(()=>Promise.resolve('unavailable'));
    const result=bench.listener.call(scope.ctx,{toolName:'bash'},next);
    expect(bench.pending.getSnapshot()).toHaveLength(1);
    await bench.releasePending();
    await expect(result).resolves.toBe('unavailable');
    expect(next).toHaveBeenCalledOnce();
    expect(bench.pending.getSnapshot()).toEqual([]);
    await scope.fiber.dispose();
  });
  it('publishes a scoped request without optional request metadata',async()=>{
    const bench=await setupPlugin();
    const scope=createScope(bench.ctx,id('s1'));
    await scope.fiber.await();
    const result=bench.listener.call(scope.ctx,{toolName:'read'},()=>Promise.resolve('unavailable'));
    const pending=bench.pending.getSnapshot()[0];
    await pending.answer('rejected');
    await expect(result).resolves.toBe('rejected');
    expect(pending).toMatchObject({toolName:'read'});
    expect(pending.callId).toBeUndefined();
    expect(pending.reason).toBeUndefined();
    await scope.fiber.dispose();
  });
  it('removes stable registrations with the plugin lifetime',async()=>{
    const bench=await setupPlugin();
    await bench.ctx.fiber.dispose();
    expect(bench.disposeSlot).toHaveBeenCalledOnce();
    expect(bench.disposeLocale).toHaveBeenCalledOnce();
  });
});

describe('package entries (spec lines 518-523)',()=>{
  it('declares its service edges and keeps the Host half inert',()=>{
    expect(inject).toEqual(['sessions','remote','uiSession','slots','locale']);
    expect(()=>{nodeApply();}).not.toThrow();
  });
});

// ---- 2. The product slot system around plugin.js ---------------------------------------------------------------
const ALLOWED={getSnapshot:()=>true,subscribe:()=>()=>{}};
/**
 * Root Context with the real product services plugin.js injects, a `session` scope from the real UiSession over the
 * spec's Session bench (Session s1 in the main view), the composer chain host as the root entry, a detail probe entry,
 * and plugin.js loaded as the ui-approval package. `remote` records the 'approval/request' listener (no backend event
 * stream in tests).
 */
async function approvalHost({detail='code',language='en'}={}) {
  const ctx=new Context();
  const bench=createSessionsBench(ctx);
  bench.sessions.scopeOf=scopeOf;
  ctx.provide('sessions',bench.sessions);
  ctx.provide('remoteAccess',{source:()=>ALLOWED});
  const slots=new SlotRegistry(ctx);
  const locale=installProductLocale(ctx,{languages:[language]});
  slots.installLocale(locale);
  sessionApply(ctx);
  slots.provideRoot({props:{useDocumentPortal:()=>createDocumentPortal(document)},hooks:{},keyedHooks:{}});
  ctx.plugin(Shortcuts,{stopSequenceMs:500});
  const listeners=[];
  ctx.provide('remote',{$on:(event,callback)=>{listeners.push([event,callback]);return ()=>{};}});
  const binding=bench.binding(sessionId('s1'));
  bench.setMainView(binding.sessionId,1);
  slots.register({name:'root',children:{'conversation.composer':{kind:'chain',scope:'session'}},
    inject:()=>({hooks:{pendingInteractions:ctx.uiSession.pendingInteractions,currentSession:ctx.uiSession.adapter.current}})},ComposerHost);
  const plugin=ctx.plugin({name:MODULE,inject,apply(scope){
    // The Loader names a plugin's module through its fiber entry; the registry reads it as the definition's module.
    scope.fiber.entry={options:{name:MODULE+'/client'}};
    apply(scope);
  }});
  await plugin.await();
  ctx.plugin({name:'probe',inject:['slots'],apply(scope){
    scope.fiber.entry={options:{name:'probe/client'}};
    scope.slots.inject('conversation.approval.detail',()=>scope.slots.register({name:'conversation.approval.detail',inject:()=>({kind:detail})},DetailProbe));
  }});
  // The test's own pending-interaction domain publishes a PendingApproval the way plugin.js's listener does.
  const publish=ctx.uiSession.registerPendingInteraction(()=>0);
  const target=document.body.appendChild(document.createElement('div'));
  const view=mountComponent(RootOutlet,target,{registry:slots.hostFace(),owner:{}});
  const settle=async()=>{for(let i=0;i<3;i++){await Promise.resolve();flushSync();}};
  await settle();
  return {ctx,bench,slots,locale,plugin,listeners,publish,target,view,settle,host:slots.hostFace(),
    listener:()=>listeners.find(([event])=>event==='approval/request')?.[1]};
}
const outlet=()=>document.querySelector('[data-slot="conversation.composer"]');

it('plugin.js wires into the product services: copy, fixed shortcuts, card factory and the composer chain entry',async()=>{
  const h=await approvalHost();
  expect(h.listeners.map(([event])=>event)).toEqual(['approval/request']);
  expect(h.host.factoryOf('conversation.approval.card')).toMatchObject({scope:'session',locale:'approval',module:MODULE,component:ApprovalCard,
    children:{'conversation.approval.detail':{kind:'single',scope:'session'}}});
  const [entry]=h.host.entriesOf('conversation.composer');
  expect(entry).toMatchObject({module:MODULE,component:ApprovalPanel,locale:'approval'});
  expect(entry.options.priority).toBe(1);
  expect(h.ctx.shortcuts.fixedCatalog.getSnapshot().filter(row=>row.group==='approval').map(({id,label,keys,group})=>({id,label,keys,group})))
    .toEqual([{id:'approval.allow',label:en.allow,keys:['Enter'],group:'approval'},{id:'approval.reject',label:en.reject,keys:['Esc'],group:'approval'}]);
  expect(h.locale.bind('approval')('escalation',{toolName:'bash'})).toBe('Tool bash requests privileged execution');
  // No pending interaction: the chain renders only the composer fallback.
  expect(outlet().querySelector('[data-chain-overlay-fallback]').getAttribute('style')).toBe('display: contents;');
  expect(outlet().querySelector('[data-approval-key]')).toBeNull();
  await h.view.destroy();
});

// ---- 2b. ApprovalPanel parity (spec lines 331-516) --------------------------------------------------------------
let ReactPortal;
const portalFor=React=>ReactPortal??=({children})=>createPortal(React.createElement('div',{'data-document-portal':'',style:{display:'contents'}},children),document.body);
/** The original dispatcher's anchors, as the product dispatcher renders them, around the original card and probe. */
function reactRenderers(React,detail,t) {
  const renderSlot=(key,owner)=>React.createElement('div',{'data-plugin':'probe','data-slot':key,style:{display:'contents'}},
    detail==='input'?React.createElement('input',{'aria-label':'Approval input','data-call-id':owner.callId})
      :React.createElement('code',{'data-call-id':owner.callId},'pnpm test'));
  return (name,input)=>React.createElement('div',{'data-plugin':MODULE,'data-slot-factory':name,style:{display:'contents'}},
    React.createElement(OApprovalCard,{...input,t,renderSlot,useDocumentPortal:()=>portalFor(React)}));
}
/** Log the pending request's settlement; `setup` may replace `answer` (spec spies). */
function track(pending,log,setup) {
  setup?.(pending,log);
  pending.result.then(value=>log.push(['result',value]),error=>log.push(['failed',error?.message??String(error)]));
  return pending;
}
/**
 * One scenario on both sides. React: the original ApprovalPanel with the spec's panelProps shape. Svelte: the
 * PendingApproval published into the real UiSession and elected by plugin.js's chain entry; the record is the chain's
 * elected output (the overlay fallback anchor is checked separately). `state[framework]` gives steps the current
 * pending request and a `replace(request)` that swaps in a new one.
 */
let current;
async function parity({request,detail='code',setup},steps) {
  const state={};
  current=state;
  const react=await run('react',OApprovalPanel,(framework,log,React)=>{
    const t=translator(en);
    const pending=track(new OPendingApproval('s1',request),log,setup);
    state.react={pending,log,replace:(next,update)=>{state.react.pending=track(new OPendingApproval('s1',next),log,setup);update({matched:state.react.pending});},
      language:update=>{const tz=translator(zh);update({t:tz,resolveReason:reason=>reason.zh,renderFactorySlot:reactRenderers(React,detail,tz)});}};
    return {matched:pending,t,resolveReason:reason=>reason.en,renderFactorySlot:reactRenderers(React,detail,t)};
  },steps);
  const svelte=await runPorted({request,detail,setup},steps,state);
  const keys=new Map();
  const stable=records=>JSON.parse(JSON.stringify(records).replace(/approval:\d+/g,token=>{
    if(!keys.has(token)) keys.set(token,'approval:<'+keys.size+'>');return keys.get(token);}));
  keys.clear();const expected=stable(react);keys.clear();const actual=stable(svelte);
  return [expected,actual,state];
}
async function runPorted({request,detail,setup},steps,state) {
  const h=await approvalHost({detail});
  const log=[];
  let remove=()=>{};
  const show=next=>{
    remove();
    const pending=track(new PendingApproval('s1',next),log,setup);
    remove=h.publish(pending,async()=>{pending.delegate();});
    state.svelte.pending=pending;
  };
  state.svelte={log,h,replace:next=>{flushSync(()=>show(next));},language:()=>{flushSync(()=>h.locale.setLocale('zh'));}};
  show(request);
  const record=[];
  const snap=()=>{
    const o=outlet();
    const root=[...o.childNodes].filter(n=>!(n.nodeType===1&&n.hasAttribute('data-chain-overlay-fallback'))).map(normalize).filter(v=>v!==null&&v!=='');
    const portals=[...document.body.children].filter(n=>n!==h.target).map(normalize);
    expect(o.querySelector(':scope > [data-chain-overlay-fallback]')?.getAttribute('style')).toBe('display: none;');
    return stableIds({root,portals});
  };
  await h.settle();
  record.push({step:'render',...snap(),log:[...log]});
  const dispatch=fn=>flushSync(fn);
  for(const [label,step] of steps) {
    await step({target:h.target,dispatch,update:undefined,query:selector=>document.body.querySelector(selector),
      queryAll:selector=>[...document.body.querySelectorAll(selector)],log,framework:'svelte',state:state.svelte});
    await h.settle();
    record.push({step:label,...snap(),log:[...log]});
  }
  remove();
  await h.view.destroy();
  h.target.remove();
  document.body.replaceChildren();
  return record;
}
const byText=(value,selector='button')=>async({queryAll,dispatch})=>{
  const node=queryAll(selector).find(n=>n.textContent===value);if(!node)throw Error('no '+selector+' '+value);dispatch(()=>node.click());};
const focus=selector=>async({query,dispatch})=>{dispatch(()=>query(selector).focus());};
const event=(selector,type,init={})=>async({query,dispatch})=>{dispatch(()=>query(selector).dispatchEvent(new Event(type,{bubbles:true,...init})));};
const group='[role="group"]';
const card=record=>record.root[0]?.children?.[0];
const busy=records=>records.map(r=>card(r)?.attributes?.['aria-busy']);
const buttons=record=>JSON.stringify(record.root).match(/"tag":"button","attributes":\{[^}]*\}/g).map(b=>b.includes('"disabled":""'));
const escalation=en.escalation.replace('{toolName}','bash');
const text=record=>JSON.stringify(record.root);

describe('ApprovalPanel parity: original React vs the port elected by the composer chain',()=>{
  it('renders fallback copy without detail and returns rejection',async()=>{
    const [e,a]=await parity({request:{toolName:'bash'}},[['reject',byText(en.reject)]]);
    expect(a).toEqual(e);
    expect(text(e[0])).toContain(escalation);
    expect(text(e[0])).toContain('"data-state":"warning"');
    expect(text(e[0])).toContain(`"aria-label":"${en['detail.aria']}","class":"body"`);
    expect(text(e[0])).not.toContain('pnpm test');
    expect(busy(e)).toEqual(['false','true']);
    expect(e[1].log).toEqual([['result','rejected']]);
    expect(buttons(e[1])).toEqual([true,true]);
  });

  it('renders correlated detail and returns allow-once',async()=>{
    const [e,a]=await parity({request:{toolName:'bash',callId:'call-1',reason:'Run this exact command'}},[['allow',byText(en.allowOnce)]]);
    expect(a).toEqual(e);
    expect(text(e[0])).toContain('Run this exact command');
    expect(text(e[0])).toContain('{"tag":"code","attributes":{"data-call-id":"call-1"},"children":["pnpm test"]}');
    expect(text(e[1])).toContain('"data-state":"ongoing"');
    expect(busy(e)).toEqual(['false','true']);
    expect(e[1].log).toEqual([['result','allowed-once']]);
  });

  it('keeps the audit reason intact and follows the UI language for presentation copy',async()=>{
    const [e,a]=await parity({request:{toolName:'bash',reason:'audit reason',displayReason:{en:'English explanation',zh:'中文说明'}}},
      [['language',async({framework,update,dispatch})=>{framework==='react'?current.react.language(update):current.svelte.language();}]]);
    expect(a).toEqual(e);
    expect(text(e[0])).toContain('English explanation');
    expect(text(e[0])).not.toContain('audit reason');
    expect(text(e[1])).toContain('中文说明');
    expect(text(e[1])).toContain(zh.waiting);
    expect(current.react.pending.reason).toBe('audit reason');
    expect(current.svelte.pending.reason).toBe('audit reason');
  });

  for(const [key,outcome] of [['Enter','allowed-once'],['Escape','rejected']])
    it(`answers the focused container with ${key} through the pending request`,async()=>{
      const press=async args=>{
        let bubbled=0;const count=()=>{bubbled++;};
        window.addEventListener('keydown',count);
        try{await keydown(group,key,{code:key})(args);}finally{window.removeEventListener('keydown',count);}
        args.log.push(['window',bubbled]);
      };
      const [e,a]=await parity({request:{toolName:'bash'}},[['focus',focus(group)],['key',press]]);
      expect(a).toEqual(e);
      expect(e.at(-1).log).toEqual([['result',outcome],['window',0]]);
      expect(current.react.pending.answerable).toBe(false);
      expect(current.svelte.pending.answerable).toBe(false);
    });

  it('leaves button Enter to its native click and rejects from the reject button',async()=>{
    const reject=`[data-approval-key] button`;
    const [e,a]=await parity({request:{toolName:'bash'}},[['focus reject',focus(reject)],
      ['enter',async args=>{const node=args.query(reject);let notCancelled;
        args.dispatch(()=>{notCancelled=node.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',code:'Enter',bubbles:true,cancelable:true}));});
        args.log.push(['not cancelled',notCancelled,current[args.framework].pending.answerable]);}],
      ['click',byText(en.reject)]]);
    expect(a).toEqual(e);
    expect(e.at(-1).log).toEqual([['not cancelled',true,true],['result','rejected']]);
  });

  it('ignores unowned input, modified keys, repeats and IME candidate keys',async()=>{
    const input='input[aria-label="Approval input"]';
    const answerable=label=>async args=>{args.log.push([label,current[args.framework].pending.answerable]);};
    const [e,a]=await parity({request:{toolName:'bash',callId:'call-1'},detail:'input'},[
      ['unfocused enter',keydown(group,'Enter',{code:'Enter'})],['check',answerable('unfocused')],
      ['focus input',focus(input)],['input enter',keydown(input,'Enter',{code:'Enter'})],['input escape',keydown(input,'Escape',{code:'Escape'})],
      ['focus group',focus(group)],
      ['tab',async args=>{let notCancelled;args.dispatch(()=>{notCancelled=args.query(group).dispatchEvent(new KeyboardEvent('keydown',{key:'Tab',code:'Tab',bubbles:true,cancelable:true}));});args.log.push(['tab',notCancelled]);}],
      ['ctrl',keydown(group,'Enter',{code:'Enter',ctrlKey:true})],['repeat',keydown(group,'Escape',{code:'Escape',repeat:true})],
      ['composing',keydown(group,'Enter',{code:'Enter',isComposing:true})],['ime',keydown(group,'Enter',{code:'Enter',keyCode:229})],
      ['composition start',event(group,'compositionstart')],['during composition',keydown(group,'Enter',{code:'Enter'})],
      ['composition end',event(group,'compositionend')],['after composition',keydown(group,'Escape',{code:'Escape'})],
      ['check',answerable('guarded')],
      ['keyup',async({query,dispatch})=>{dispatch(()=>query(group).dispatchEvent(new KeyboardEvent('keyup',{key:'Escape',code:'Escape',bubbles:true})));}],
      ['enter',keydown(group,'Enter',{code:'Enter'})],
    ]);
    expect(a).toEqual(e);
    expect(e.at(-1).log).toEqual([['unfocused',true],['tab',true],['guarded',true],['result','allowed-once']]);
  });

  it('locks keyboard and click submissions synchronously while the answer is pending',async()=>{
    const gates=[];
    const setup=(pending,log)=>{const gate=Promise.withResolvers();gates.push(gate);
      pending.answer=outcome=>{log.push(['answer',outcome]);return gate.promise;};};
    const [e,a]=await parity({request:{toolName:'bash'},setup},[['focus',focus(group)],['enter',keydown(group,'Enter',{code:'Enter'})],
      ['escape',keydown(group,'Escape',{code:'Escape'})],['reject',byText(en.reject)],
      ['release',async args=>{gates.at(-1).resolve(undefined);const p=current[args.framework].pending;p.abort(new Error('test cleanup'));}]]);
    expect(a).toEqual(e);
    expect(e.at(-1).log).toEqual([['answer','allowed-once'],['failed','test cleanup']]);
  });

  it('does not settle an aborted request or let its late rejection unlock its replacement',async()=>{
    const gates=[];
    const setup=(pending,log)=>{
      if(pending.toolName!=='bash'){const real=pending.answer.bind(pending);pending.answer=outcome=>{log.push(['second answer',outcome]);return real(outcome);};return;}
      const gate=Promise.withResolvers();gates.push(gate);pending.answer=outcome=>{log.push(['first answer',outcome]);return gate.promise;};};
    const [e,a]=await parity({request:{toolName:'bash'},setup},[
      ['focus',focus(group)],['enter',keydown(group,'Enter',{code:'Enter'})],
      ['abort first',async args=>{current[args.framework].pending.abort(new Error('request withdrawn'));}],
      ['replace',async args=>{args.dispatch(()=>{});current[args.framework].replace({toolName:'read'},args.update);}],
      ['late failure',async()=>{gates.at(-1).reject(new Error('late transport failure'));}],
      ['abort second',async args=>{current[args.framework].pending.abort(new Error('request withdrawn'));}],
      ['focus again',focus(group)],['enter again',keydown(group,'Enter',{code:'Enter'})],['reject',byText(en.reject)],
    ]);
    expect(a).toEqual(e);
    const late=e.findIndex(r=>r.step==='late failure');
    expect(buttons(e[late])).toEqual([false,false]);
    expect(e.at(-1).log).toEqual([['first answer','allowed-once'],['failed','request withdrawn'],['failed','request withdrawn']]);
  });

  it('re-enables actions when answering fails',async()=>{
    const setup=(pending,log)=>{pending.answer=outcome=>{log.push(['answer',outcome]);return Promise.reject(new Error('transport closed'));};};
    const [e,a]=await parity({request:{toolName:'bash'},setup},[
      ['allow',async args=>{await byText(en.allowOnce)(args);args.log.push(['disabled at once',args.queryAll('[data-approval-key] button').map(b=>b.disabled)]);}],
      ['cleanup',async args=>{current[args.framework].pending.abort(new Error('test cleanup'));}]]);
    expect(a).toEqual(e);
    expect(e[1].log).toEqual([['answer','allowed-once'],['disabled at once',[true,true]]]);
    expect(buttons(e[1])).toEqual([false,false]);
    expect(busy(e)).toEqual(['false','false','false']);
  });
});

// ---- 3. End to end over the remote 'approval/request' listener --------------------------------------------------
describe('approval/request through plugin.js, the UiSession and the composer chain',()=>{
  const takeover=()=>outlet().querySelector('[data-slot-factory="conversation.approval.card"] [data-approval-key]');
  const fallbackStyle=()=>outlet().querySelector(':scope > [data-chain-overlay-fallback]').getAttribute('style');
  async function request(h,body,next=vi.fn(()=>Promise.resolve('unavailable')),scoped=true) {
    const scope=createScope(h.ctx,sessionId('s1'));
    await scope.fiber.await();
    const result=h.listener().call(scoped?scope.ctx:h.ctx,body,next);
    const outcome=result.then(value=>['resolved',value],error=>['rejected',error]);
    await h.settle();
    return {scope,next,outcome};
  }

  it('takes over the composer for a scoped request, answers it from the card, and gives the composer back',async()=>{
    const h=await approvalHost();
    const {next,outcome}=await request(h,{toolName:'bash',callId:'call-1',reason:'Run this exact command'});
    expect(ctxPending(h)).toMatchObject({kind:'approval',sessionId:'s1',toolName:'bash',callId:'call-1'});
    expect(fallbackStyle()).toBe('display: none;');
    expect(outlet().getAttribute('data-plugin')).toBe(MODULE);
    expect(takeover().textContent).toContain('Run this exact command');
    expect(takeover().querySelector('[data-slot="conversation.approval.detail"] code').getAttribute('data-call-id')).toBe('call-1');
    flushSync(()=>[...takeover().querySelectorAll('button')].find(b=>b.textContent===en.allowOnce).click());
    expect(await outcome).toEqual(['resolved','allowed-once']);
    await h.settle();
    expect(next).not.toHaveBeenCalled();
    expect(h.ctx.uiSession.pendingInteractions.getSnapshot().size).toBe(0);
    expect(takeover()).toBeNull();
    expect(fallbackStyle()).toBe('display: contents;');
    await h.view.destroy();
  });

  it('falls back to the composer copy for a request without reason, answered with Escape',async()=>{
    const h=await approvalHost();
    const {outcome}=await request(h,{toolName:'read'});
    expect(takeover().textContent).toContain(en.escalation.replace('{toolName}','read'));
    const body=takeover().querySelector('[role="group"]');
    flushSync(()=>body.focus());
    flushSync(()=>body.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',code:'Escape',bubbles:true,cancelable:true})));
    expect(await outcome).toEqual(['resolved','rejected']);
    await h.view.destroy();
  });

  it('delegates an unscoped request without rendering anything',async()=>{
    const h=await approvalHost();
    const {next,outcome}=await request(h,{toolName:'bash'},undefined,false);
    expect(await outcome).toEqual(['resolved','unavailable']);
    expect(next).toHaveBeenCalledOnce();
    expect(takeover()).toBeNull();
    await h.view.destroy();
  });

  it('withdraws the takeover when the Host cancels the request',async()=>{
    const h=await approvalHost();
    const controller=new AbortController();
    const reason=new Error('cancelled by host');
    const {outcome}=await request(h,{toolName:'bash',signal:controller.signal});
    expect(takeover()).not.toBeNull();
    controller.abort(reason);
    expect(await outcome).toEqual(['rejected',reason]);
    await h.settle();
    expect(takeover()).toBeNull();
    expect(fallbackStyle()).toBe('display: contents;');
    await h.view.destroy();
  });

  it('delegates an open request to the next listener when the plugin unloads',async()=>{
    const h=await approvalHost();
    const {next,outcome}=await request(h,{toolName:'bash'});
    expect(takeover()).not.toBeNull();
    await h.plugin.dispose();
    expect(await outcome).toEqual(['resolved','unavailable']);
    expect(next).toHaveBeenCalledOnce();
    await h.settle();
    expect(takeover()).toBeNull();
    expect(h.host.entriesOf('conversation.composer')).toEqual([]);
    expect(h.ctx.shortcuts.fixedCatalog.getSnapshot().filter(row=>row.group==='approval')).toEqual([]);
    await h.view.destroy();
  });
});
const ctxPending=h=>h.ctx.uiSession.pendingInteractions.getSnapshot().get('s1');

// ---- 4. ApprovalWarning pointer/focus timing (spec lines 586-730) -----------------------------------------------
// Each spec case runs on the ORIGINAL React ApprovalWarning (with the original document portal and Modal) and on the
// port, through the same browser-shaped events: entering an element fires pointerover + pointerenter, leaving it
// pointerout + pointerleave (React derives onPointerEnter/Leave from over/out, Svelte listens to enter/leave), focus
// moves through element.focus()/blur(), timers are vitest fake timers. Every expectation of the spec is checked on
// both sides, and the normalized DOM after each case must be equal.
import {ApprovalWarning as OApprovalWarning} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-approval/src/client/ApprovalWarning.tsx';
import {Modal as OModal} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/Modal.tsx';
import {createDocumentPortal as oCreateDocumentPortal} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-renderer/src/client/document-portal.tsx';
import {loadReact,snapshot} from './experimental-ui-kit.js';
import WarningProbe from './approval-warning-probe.svelte';

const RISKS={label:'Risks',title:'Computer use risks',detail:'Background control.'};
let OPortal;
/** Mount the warning scene; returns DOM queries and an `act` that flushes the framework after a change. */
async function warningScene(framework,scene={}) {
  const target=document.body.appendChild(document.createElement('div'));
  const props={warning:RISKS,before:false,after:false,outside:false,modal:false,onClose:()=>{},...scene};
  let act,update,destroy;
  if(framework==='react') {
    const {React,createRoot,act:reactAct}=await loadReact();
    OPortal??=oCreateDocumentPortal(document);
    const root=createRoot(target);
    const Scene=p=>React.createElement(React.Fragment,null,
      p.before&&React.createElement('button',null,'Before'),
      React.createElement(OApprovalWarning,{Portal:OPortal,warning:p.warning}),
      p.after&&React.createElement('button',null,'After'),
      p.outside&&React.createElement('button',null,'Outside'),
      p.modal&&React.createElement(OModal,{open:true,title:'Foreground',closeLabel:'Close modal',onClose:p.onClose}));
    let current=props;
    act=fn=>{let out;reactAct(()=>{out=fn();});return out;};
    update=next=>{current={...current,...next};act(()=>root.render(React.createElement(Scene,current)));};
    destroy=()=>act(()=>root.unmount());
    update({});
  } else {
    const view=mountComponent(WarningProbe,target,{...props,Portal:createDocumentPortal(document)});
    act=fn=>{let out;flushSync(()=>{out=fn();});return out;};
    update=next=>view.update(next);
    destroy=()=>view.destroy();
  }
  const named=(node,name)=>(node.getAttribute('aria-label')??node.textContent).trim()===name;
  const labelled=node=>document.getElementById(node.getAttribute('aria-labelledby'))?.textContent;
  const h={
    framework,target,act,update,
    button:name=>[...document.querySelectorAll('button')].find(node=>named(node,name)),
    dialog:name=>[...document.querySelectorAll('[role="dialog"]')].find(node=>name===undefined||labelled(node)===name||node.getAttribute('aria-label')===name)??null,
    pointer(node,direction,pointerType='mouse') {
      for(const type of direction==='in'?['pointerover','pointerenter']:['pointerout','pointerleave']) {
        const event=new Event(type,{bubbles:type==='pointerover'||type==='pointerout'});
        Object.defineProperty(event,'pointerType',{value:pointerType});
        act(()=>node.dispatchEvent(event));
      }
    },
    fire:(node,event)=>act(()=>node.dispatchEvent(event)),
    key:(node,init,type='keydown')=>act(()=>node.dispatchEvent(new KeyboardEvent(type,{bubbles:true,cancelable:true,...init}))),
    click:node=>act(()=>node.click()),
    focus:node=>act(()=>node.focus()),
    blur:node=>act(()=>node.blur()),
    advance:ms=>act(()=>{vi.advanceTimersByTime(ms);}),
    snapshot:()=>JSON.parse(JSON.stringify(snapshot(target)).replace(/--dsh-(approval-warning|menu)-[\w-]+/g,'--dsh-$1-<id>')),
    async destroy(){await destroy();target.remove();document.body.replaceChildren();},
  };
  return h;
}
/** Run one spec case on both frameworks; the closing DOM of the two runs must match. */
function bothWarning(name,scene,body) {
  it(`ApprovalWarning: ${name}`,async()=>{
    const ends={};
    for(const framework of ['react','svelte']) {
      const h=await warningScene(framework,typeof scene==='function'?scene():scene);
      try { await body(h); ends[framework]=h.snapshot(); }
      catch(error){ error.message=`[${framework}] ${error.message}`; throw error; }
      finally { vi.useRealTimers(); vi.restoreAllMocks(); vi.unstubAllGlobals(); await h.destroy(); }
    }
    expect(ends.svelte).toEqual(ends.react);
  });
}

bothWarning('keeps risk details readable across the pointer gap and after a touch tap',{},async(h)=>{
  vi.useFakeTimers();
  vi.stubGlobal('matchMedia',vi.fn(()=>({matches:true,addEventListener(){},removeEventListener(){}})));
  const trigger=h.button('Risks');
  h.pointer(trigger,'in');
  const dialog=h.dialog('Computer use risks');
  expect(dialog).not.toBeNull();
  expect(document.activeElement).toBe(document.body);
  h.pointer(trigger,'out');
  h.advance(100);
  h.pointer(dialog,'in');
  h.advance(200);
  expect(h.dialog('Computer use risks')).toBe(dialog);
  h.pointer(dialog,'out');
  h.advance(200);
  expect(h.dialog()).toBeNull();
  h.pointer(trigger,'in','touch');
  expect(h.dialog()).toBeNull();
  h.click(trigger);
  h.pointer(trigger,'out','touch');
  h.advance(200);
  expect(h.dialog('Computer use risks')).not.toBeNull();
});

bothWarning('leaves Escape to composition and dismisses risk details when a modal takes focus',{},async(h)=>{
  const onClose=vi.fn();
  h.click(h.button('Risks'));
  h.fire(document,new Event('compositionstart'));
  h.key(document,{key:'Escape'});
  expect(h.dialog('Computer use risks')).not.toBeNull();
  h.fire(document,new Event('compositionend'));
  h.key(document,{key:'Escape'},'keyup');
  h.key(document,{key:'Escape',shiftKey:true});
  expect(h.dialog('Computer use risks')).not.toBeNull();
  h.act(()=>h.update({modal:true,onClose}));
  const modal=h.dialog('Foreground');
  expect(modal).not.toBeNull();
  expect(h.dialog('Computer use risks')).toBeNull();
  h.focus(modal);
  h.key(modal,{key:'Escape'});
  expect(onClose).toHaveBeenCalledOnce();
  expect(document.activeElement).toBe(modal);
  expect(h.dialog('Computer use risks')).toBeNull();
  h.click(h.button('Risks'));
  expect(h.dialog('Computer use risks')).toBeNull();
  expect(document.activeElement).toBe(modal);
});

bothWarning('keeps risk details open for keyboard focus and closes when focus leaves',{outside:true},async(h)=>{
  vi.useFakeTimers();
  const trigger=h.button('Risks');
  const focusVisible=vi.spyOn(trigger,'matches').mockReturnValue(false);
  h.focus(trigger);
  expect(h.dialog()).toBeNull();
  h.click(trigger);
  const dialog=h.dialog('Computer use risks');
  vi.spyOn(dialog,'matches').mockImplementation(selector=>selector===':focus-visible');
  h.focus(dialog);
  h.pointer(dialog,'out');
  h.advance(200);
  expect(h.dialog()).toBe(dialog);
  focusVisible.mockImplementation(selector=>selector===':focus-visible');
  h.focus(trigger);
  h.pointer(trigger,'out');
  h.advance(200);
  expect(h.dialog()).toBe(dialog);
  h.focus(h.button('Outside'));
  expect(h.dialog()).toBeNull();
  h.click(trigger);
  h.focus(h.dialog());
  h.blur(h.dialog());
  expect(h.dialog()).toBeNull();
});

bothWarning('dismisses pointer-focused risk details when the pointer leaves',{},async(h)=>{
  vi.useFakeTimers();
  h.click(h.button('Risks'));
  const dialog=h.dialog('Computer use risks');
  vi.spyOn(dialog,'matches').mockReturnValue(false);
  h.focus(dialog);
  h.pointer(dialog,'out');
  h.advance(200);
  expect(h.dialog()).toBeNull();
});

bothWarning('ignores repeated Escape and restores focus when dismissing focused risk details',{},async(h)=>{
  const trigger=h.button('Risks');
  h.click(trigger);
  const dialog=h.dialog('Computer use risks');
  h.focus(dialog);
  h.key(dialog,{key:'Escape',repeat:true});
  expect(h.dialog()).toBe(dialog);
  expect(document.activeElement).toBe(dialog);
  h.key(dialog,{key:'Escape'});
  expect(h.dialog()).toBeNull();
  expect(document.activeElement).toBe(trigger);
});

bothWarning('dismisses hover-open risks when focus moves elsewhere without taking focus on open',{before:true,after:true},async(h)=>{
  const before=h.button('Before');
  const after=h.button('After');
  h.focus(before);
  h.click(h.button('Risks'));
  expect(document.activeElement).toBe(before);
  expect(h.dialog('Computer use risks')).not.toBeNull();
  h.focus(after);
  expect(h.dialog()).toBeNull();
  expect(document.activeElement).toBe(after);
});

for(const reason of ['window blur','hidden tab'])
  bothWarning(`dismisses risk details on ${reason} without restoring focus`,{},async(h)=>{
    const trigger=h.button('Risks');
    h.click(trigger);
    h.fire(document,new Event('visibilitychange'));
    expect(h.dialog()).not.toBeNull();
    if(reason==='window blur') h.fire(window,new Event('blur'));
    else {
      vi.spyOn(document,'visibilityState','get').mockReturnValue('hidden');
      h.fire(document,new Event('visibilitychange'));
    }
    expect(h.dialog()).toBeNull();
    expect(document.activeElement).toBe(document.body);
    h.fire(window,new Event('focus'));
    expect(trigger.getAttribute('aria-expanded')).toBe('false');
  });

// The card-level cases at spec lines 525-584 ('settles a fixed application decision through allow/reject/always/
// keyboard', 'opens and dismisses risk details without answering the approval') are replayed as DOM parity in
// cua-approval-card.test.js.
