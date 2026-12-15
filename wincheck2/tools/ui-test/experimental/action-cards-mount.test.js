// @vitest-environment jsdom
// ui-action-cards in the product slot system: app/src/action-cards/register.js loaded as the
// '@deepseek-ai/dsh-client-ui-action-cards' plugin on a root Context with the real SlotRegistry, product locale, the real
// UiSession (app/src/session-scope) over the ui-session spec's Session bench, and a root entry standing in for the
// turn-tail and General settings hosts (action-cards-host.svelte). Checks what the specs cannot: the turnTail entry
// receives the owner `turn`, the binding's `useProjection` keyed hook, the injected face (`useBodies`, `act`, `bind`)
// and `t`; a kind registers a Svelte body; the settings row follows the config form; unloading removes everything.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/action-cards-mount.test.js
import {afterEach,expect,it,vi} from 'vitest';
import {flushSync} from 'svelte';
import {mountComponent} from '../mount.svelte.js';
import {createSessionsBench,roots,sessionId} from './session-bench.js';
import {Context} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {installProductLocale} from '../../../app/src/product-locale.js';
import {apply as sessionApply} from '../../../app/src/session-scope/index.js';
import {scopeOf} from '../../../app/src/client-modules/packages/api/session-controller/src/client/scope.js';
import {createDocumentPortal} from '../../../app/src/renderer-host.js';
import RootOutlet from '../../../app/src/RootOutlet.svelte';
import * as plugin from '../../../app/src/action-cards/register.js';
import {HiddenCardBlock} from '../../../app/src/action-cards/HiddenCardBlock.js';
import {en,zh} from '../../../app/src/ported/packages/client/ui-action-cards/src/client/locales.ts';
import Host from './action-cards-host.svelte';
import KindBody from './action-card-kind-body.svelte';

const ALLOWED={getSnapshot:()=>true,subscribe:()=>()=>{}};
const views=[];
afterEach(async()=>{
  // The outlets go before their Contexts, whose disposal withdraws the root entry they render.
  for(const view of views.splice(0)) await view.destroy();
  document.body.replaceChildren();
  await Promise.all(roots.splice(0).map(ctx=>ctx.fiber.dispose()));
});

/** A snapshot store with a setter. */
function store(value) {
  const listeners=new Set();
  return {getSnapshot:()=>value,subscribe:(listener)=>{listeners.add(listener);return ()=>{listeners.delete(listener);};},
    set(next){value=next;for(const listener of [...listeners]) listener();}};
}
const settle=async()=>{for(let i=0;i<5;i+=1){await new Promise(resolve=>setTimeout(resolve));flushSync();}};
const turnOf=({ended=true,closing={}}={})=>({turn:3,start:undefined,end:ended?{type:'turn/end',seq:6,time:0,data:{turn:3,reason:{kind:'completed'}}}:undefined,
  status:ended?'closed':'open',steps:[],data:{get:key=>key==='turn-tail'?{closing}:undefined,source:()=>store(undefined)}});
const proposal={cardId:'card-1',turn:3,action:'make_page',title:'Counter',brief:'Keep my task count visible.',details:{}};

async function mounted({language='en',served=true}={}) {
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
  const act=vi.fn(async()=>({ok:true,value:{status:'accepted'}}));
  ctx.provide('remote',{actionCards:{act}});
  ctx.provide('remote.actionCards',{act});
  // The `action-cards` config form: its snapshot, and a write the Host accepts.
  const snapshot=store({status:'ready',value:{enabled:true},base:{},user:{},revision:0,writable:true});
  const form={getSnapshot:snapshot.getSnapshot,subscribe:snapshot.subscribe,set:vi.fn(async(key,value)=>{
    const current=snapshot.getSnapshot();
    snapshot.set({...current,value:{...current.value,[key]:value}});
    return true;
  })};
  const configForms={get:vi.fn(()=>form),whileServed:vi.fn((namespaces,register)=>served?register(new Set(namespaces)):()=>{})};
  ctx.provide('configForms',configForms);
  const binding=bench.binding(sessionId('s1'));
  bench.setMainView(binding.sessionId,1);
  const turn=store(turnOf());
  slots.register({name:'root',children:{
    'conversation.chat.turnTail':{kind:'list',scope:'session'},
    'conversation.chat.markdown.fence':{kind:'hoc',scope:'session'},
    'settings.general.group.display.item':{kind:'list',scope:'root'},
  },inject:()=>({hooks:{turn}})},Host);
  const fiber=ctx.plugin({name:plugin.name,inject:plugin.inject,apply(scope){
    scope.fiber.entry={options:{name:plugin.name+'/client'}};
    plugin.apply(scope);
  }});
  await fiber.await();
  const target=document.body.appendChild(document.createElement('div'));
  views.push(mountComponent(RootOutlet,target,{registry:slots.hostFace(),owner:{}}));
  await settle();
  return {ctx,slots,binding,turn,act,form,configForms,fiber,target,
    view:binding.session.projections.faceOf('actionCards'),host:slots.hostFace()};
}
const card=()=>document.querySelector('[data-tail-host] section[data-action-card]');

it('places the Session projection\'s card after its ended Turn and sends Not now for the displayed Session',async()=>{
  const h=await mounted();
  expect(card()).toBeNull();
  h.view.set({decisions:{},proposals:{[proposal.cardId]:proposal}});
  await settle();
  expect(card().getAttribute('aria-label')).toBe('Counter');
  expect(card().textContent).toContain('Keep my task count visible.');
  const dismiss=[...card().querySelectorAll('button')].find(button=>button.textContent===en.dismiss);
  flushSync(()=>dismiss.click());
  await settle();
  expect(h.act).toHaveBeenCalledWith('s1','card-1','dismiss',undefined);
  expect(card().querySelector('[role=alert]')).toBeNull();
  // The recorded decision replaces Not now with its status.
  h.view.set({decisions:{'card-1':{cardId:'card-1',action:'make_page',phase:'dismissed'}},proposals:{[proposal.cardId]:proposal}});
  await settle();
  expect(card().querySelector('[role=status]').textContent).toBe(en.dismissed);
  expect([...card().querySelectorAll('button')].some(button=>button.textContent===en.dismiss)).toBe(false);
  // An open Turn, or one that ended without answer text, shows nothing.
  h.turn.set(turnOf({ended:false}));
  await settle();
  expect(card()).toBeNull();
  h.turn.set(turnOf({closing:null}));
  await settle();
  expect(card()).toBeNull();
});

it('reports a Remote failure as a lost reply',async()=>{
  const h=await mounted({language:'zh'});
  h.act.mockResolvedValueOnce({ok:false,error:{message:'gone'}});
  h.view.set({decisions:{},proposals:{[proposal.cardId]:proposal}});
  await settle();
  const dismiss=[...card().querySelectorAll('button')].find(button=>button.textContent===zh.dismiss);
  flushSync(()=>dismiss.click());
  await settle();
  expect(card().querySelector('[role=alert]').textContent).toBe(zh.transport);
});

it('renders a kind\'s Svelte body with its own copy and a card-bound action while the kind is loaded',async()=>{
  const h=await mounted();
  h.view.set({decisions:{},proposals:{[proposal.cardId]:proposal}});
  const kind=h.ctx.plugin({inject:['actionCards','locale'],apply(scope){
    scope.effect(()=>scope.locale.register('testKind',{en:{create:'Create page'}}));
    scope.effect(()=>scope.actionCards.register({action:'make_page',locale:'testKind',Body:KindBody}));
  }});
  await kind.await();
  await settle();
  const body=card().querySelector('[data-kind-body]');
  expect(body.getAttribute('data-kind-body')).toBe('new');
  expect(body.querySelector('strong').textContent).toBe('Counter');
  expect(body.textContent).toContain('Short details');
  const create=[...body.querySelectorAll('button')].find(button=>button.textContent==='Create page');
  flushSync(()=>create.click());
  await settle();
  expect(h.act).toHaveBeenCalledWith('s1','card-1','create',{slot:'page'});
  await kind.dispose();
  await settle();
  expect(card().querySelector('[data-kind-body]')).toBeNull();
  expect([...card().querySelectorAll('button')].some(button=>button.textContent===en.dismiss)).toBe(true);
});

it('adds the General settings switch while the Host serves action-cards and writes it',async()=>{
  const h=await mounted();
  expect(h.configForms.whileServed).toHaveBeenCalledWith(['action-cards'],expect.any(Function));
  const [entry]=h.host.entriesOf('settings.general.group.display.item');
  expect(entry.options).toMatchObject({id:'action-cards',order:13});
  const toggle=document.querySelector('[data-settings-host] [role=switch]');
  expect(toggle.getAttribute('aria-label')).toBe(en['settings.title']);
  expect(toggle.getAttribute('aria-checked')).toBe('true');
  flushSync(()=>toggle.click());
  await settle();
  expect(h.form.set).toHaveBeenCalledWith('enabled',false);
  expect(document.querySelector('[data-settings-host] [role=switch]').getAttribute('aria-checked')).toBe('false');
  // While the Host does not serve the namespace, the row is absent.
  const unserved=await mounted({served:false});
  expect(unserved.host.entriesOf('settings.general.group.display.item')).toHaveLength(0);
});

it('registers the hidden block for action-card fences and removes every contribution on unload',async()=>{
  const h=await mounted();
  expect(h.host.entriesOf('conversation.chat.markdown.fence').map(entry=>[entry.options.key,entry.component])).toEqual([['action-card',HiddenCardBlock]]);
  // A Svelte 5 component that adds nothing at its anchor.
  const target=document.createElement('div');
  const {mount,unmount}=await import('svelte');
  const block=mount(HiddenCardBlock,{target,props:{lang:'action-card',code:'{"action":"make_page"}',streaming:false}});
  flushSync();
  // Only mount's own anchor stays: no element and no text.
  expect(target.children.length).toBe(0);
  expect(target.textContent).toBe('');
  unmount(block);
  h.view.set({decisions:{},proposals:{[proposal.cardId]:proposal}});
  await settle();
  expect(card()).toBeTruthy();
  expect(h.ctx.get('actionCards')).toBeTruthy();
  await h.fiber.dispose();
  await settle();
  expect(card()).toBeNull();
  expect(h.host.entriesOf('conversation.chat.turnTail')).toHaveLength(0);
  expect(h.host.entriesOf('conversation.chat.markdown.fence')).toHaveLength(0);
  expect(h.host.entriesOf('settings.general.group.display.item')).toHaveLength(0);
  expect(h.ctx.get('actionCards')).toBeUndefined();
});
