// ui-plan registration: the port (app/src/plan/plugin.js) loads as the Loader loads it on a real SlotRegistry with the
// product locale and a real UiSession over session-bench.js, after the product ui-conversation half (uiConversation, the
// composer with its `conversation.input.plan` seat), the ui-chat half (the Chat target, the 'turn-tail' node with its
// `conversation.chat.turnTail` list) and the carried client resources plugin (`resources`, the root `resource` keyed
// hook). The right sidebar is the product's: the carried SidebarRightTabRegistry and controller wired as
// app/src/sidebar-session-host.js wires them, and a tab body rendered through app/src/SidebarTab.svelte under the
// product root's tab seats (guide-slots.js tabSeats, main.js:22). Remotes are stubs.
// Not hosted by the product: `conversation.plan-review.actions` (ui-user-questions PlanReviewPanel.tsx:64), so only
// its entry and inject face are checked.
import {afterEach,expect,it,vi} from 'vitest';
import {flushSync} from 'svelte';
import {bench,install,slot,tick} from './plan/registration-bench.js';
import {mountComponent} from '../mount.svelte.js';
import * as planModule from '../../../app/src/plan/plugin.js';
import * as resourcesModule from '../../../app/src/client-modules/packages/client/resources/src/client/index.js';
import {SidebarRightTabRegistry} from '../../../app/src/client-modules/packages/client/ui-sidebar-right/src/client/tab-registry.js';
import {createSidebarRightController} from '../../../app/src/client-modules/packages/client/ui-sidebar-right/src/client/service.js';
import {createSidebarRightStore} from '../../../app/src/client-modules/packages/client/ui-sidebar-right/src/client/stores.js';
import {tabSeats} from '../../../app/src/guide-slots.js';
import SidebarTab from '../../../app/src/SidebarTab.svelte';
import {createSnapshotStore} from '../../../app/src/ported/packages/client/store/src/index.ts';
import PlanChip from '../../../app/src/plan/PlanChip.svelte';
import PlanCards from '../../../app/src/plan/PlanCards.svelte';
import PlanReviewOpen from '../../../app/src/plan/PlanReviewOpen.svelte';
import PlanPreview from '../../../app/src/plan/PlanPreview.svelte';
import PlanTitle from '../../../app/src/plan/PlanTitle.svelte';
import {planDefinition} from '../../../app/src/client-modules/packages/client/ui-plan/src/client/plan-definition.js';
import {at} from './ui2-core-history.js';

const plan={...planModule,name:'@deepseek-ai/dsh-client-ui-plan'};
const resources={...resourcesModule,name:'@deepseek-ai/dsh-client-resources'};
const PREVIEW_ID='@deepseek-ai/dsh-client-ui-plan';
const MARKDOWN='# Keep this plan\n\n- Review\n- Implement';
const CALL=at(3,'tool/call',{turn:1,step:1,name:'exit_plan_mode',callId:'call-1',arguments:JSON.stringify({plan:MARKDOWN})});
const cleanups=[];
afterEach(async()=>{for(const cleanup of cleanups.splice(0).reverse()) await cleanup();document.body.replaceChildren();});

/** The product sidebar services (sidebar-session-host.js:20-28) and one adopted, on-screen store for s1. */
function sidebar(ctx) {
  const tabs=new SidebarRightTabRegistry(ctx);
  const service=createSidebarRightController(tabs,(address,signal)=>ctx.resources.pin(address,signal),{
    autoFullscreen:()=>false,openWithFocus:(_id,open)=>{open();},closeWithFocus:(_id,_pane,close)=>{close();}});
  ctx.provide('sidebarRightTabs',tabs);
  ctx.provide('sidebarRight',service.controller);
  ctx.provide('shortcuts',{catalog:createSnapshotStore([])});
  const store=createSidebarRightStore(()=>({kind:'guide',title:'Guide'})).create('s1');
  /** Adopt and show s1's store once `resources` exists (the pin reads it). */
  const open=()=>{
    const release=service.adopt('s1',store);
    store.actions.open('s1');
    service.show('s1');
    cleanups.push(()=>{service.show(undefined);release();service.controller.tabDomain.dispose();});
  };
  return {tabs,service,store,open};
}
function remotes() {
  const execute=vi.fn(async()=>({ok:true,value:{commandId:'c1',result:{kind:'success'}}}));
  const events=vi.fn(async()=>({ok:true,value:{cursor:9,records:[CALL],hasMore:false}}));
  const session={modelCatalog:()=>new Promise(()=>{}),selectModel:async()=>({ok:true}),cancel:async()=>({ok:true}),
    prompt:async()=>({ok:true,value:{accepted:true}}),events,page:vi.fn()};
  return {execute,events,remote:{commands:{execute},session}};
}

it('loads on the real registry: inject list, Definition, resource provider, sidebar type and its five seats',async()=>{
  expect(plan.inject).toEqual(['slots','remote','remote.commands','remote.session','sessions','locale','uiConversation','resources','sidebarRight','sidebarRightTabs']);
  const r=remotes();
  let bar;
  const b=await bench({plugins:[resources,plan],remote:r.remote,extra:ctx=>{bar=sidebar(ctx);},children:{
    'conversation.plan-review.actions':{kind:'list',scope:'session'},...tabSeats}});
  cleanups.push(b.dispose);
  bar.open();
  const service=b.ctx.get('uiConversation');
  expect(service.events.entries()).toContain(planDefinition);
  const type=bar.tabs.get('plan');
  expect(type).toMatchObject({id:PREVIEW_ID,kind:'plan',priority:'builtin'});
  expect(type.canOpen('dsh-resource://plan/s1/call-1')).toBe(true);
  expect(type.canOpen('file:///plan.md')).toBe(false);
  expect(type.title()).toBe(b.ctx.get('locale').bind('plan')('preview.title'));
  const entry=(name,match)=>b.host.entriesOf(name).find(match);
  expect(entry('conversation.input.plan',e=>e.module===plan.name)).toMatchObject({component:PlanChip,locale:'plan'});
  expect(entry('conversation.chat.turnTail',e=>e.options.id===PREVIEW_ID)).toMatchObject({component:PlanCards,module:plan.name,locale:'plan'});
  expect(entry('conversation.plan-review.actions',e=>e.options.id===PREVIEW_ID)).toMatchObject({component:PlanReviewOpen,locale:'plan'});
  expect(entry('sidebar.right.pane.tab',e=>e.options.key===PREVIEW_ID)).toMatchObject({component:PlanPreview,locale:'plan'});
  expect(entry('sidebar.right.pane.tab.title',e=>e.options.key===PREVIEW_ID)).toMatchObject({component:PlanTitle});
  // The review opener: the inject face exposes the sidebar's on-screen Session source and opens a temporary document.
  const review=entry('conversation.plan-review.actions',e=>e.options.id===PREVIEW_ID).inject('s1');
  expect(review.hooks.sidebarMounted).toBe(b.ctx.get('sidebarRight').mounted);
  review.openReview({plan:'# Temporary\n\nbody'},'question:1');
  const contents=()=>Object.values(bar.store.getSnapshot().bySession.s1.layout.tabs).map(tab=>tab.contentId);
  expect(contents().some(address=>address.startsWith('dsh-resource://plan-review/s1/'))).toBe(true);
  await b.fibers.at(-1).dispose();
  expect(service.events.entries()).not.toContain(planDefinition);
  expect(bar.tabs.get('plan')).toBeUndefined();
  for(const name of ['conversation.input.plan','conversation.chat.turnTail','conversation.plan-review.actions','sidebar.right.pane.tab.title'])
    expect(b.host.entriesOf(name).filter(e=>e.module===plan.name)).toEqual([]);
});

it('shows the plan chip in the product composer from the plan projection and executes /plan off',async()=>{
  const r=remotes();
  let bar;
  const b=await bench({plugins:[resources,plan],remote:r.remote,extra:ctx=>{bar=sidebar(ctx);}});
  cleanups.push(b.dispose);
  bar.open();
  const seat=slot('conversation.input.plan');
  expect(seat.closest('[data-composer-card]')).toBeTruthy();
  expect(seat.querySelector('button')).toBeNull();
  b.binding.session.projections.faceOf('plan').set({active:true,pending:false});
  await tick(5);
  expect(seat.getAttribute('data-plugin')).toBe(plan.name);
  const chip=seat.querySelector('button');
  expect(chip.getAttribute('aria-label')).toBe(b.ctx.get('locale').bind('plan')('chip.on.aria'));
  flushSync(()=>chip.click());
  await tick(5);
  expect(r.execute).toHaveBeenCalledExactlyOnceWith('s1','/plan off',[]);
  b.binding.session.projections.faceOf('plan').set({active:true,pending:true});
  await tick(5);
  expect(seat.querySelector('button')).toBeNull();
});

// The 'turn-tail' node as SessionTranscript passes it for Turn 1 (ui2-core-registration.test.js TAIL), without a
// closing reply.
const TAIL={node:{kind:'turn-tail',key:'tail',location:{kind:'turn',turn:{turn:1,status:'closed',end:{seq:10}}},
  data:{turn:1,seq:10,time:1,branchUnavailable:false,closing:null}},useChat:select=>select({nodes:new Map(),
  locations:{getTurn:()=>[]},timeline:{turnOrder:[1]}}),useTurnData:()=>undefined};

it('lists the Turn’s submitted plan in the product Turn tail and opens it in the sidebar, whose tab renders the plan',async()=>{
  const r=remotes();
  let bar;
  const tail=createSnapshotStore(undefined);
  const b=await bench({plugins:[resources,plan],remote:r.remote,extra:ctx=>{bar=sidebar(ctx);},mode:'tail',owner:{hooks:{tail}},
    main:false,children:{'conversation.chat.node':{kind:'keyed',scope:'session'},...tabSeats}});
  cleanups.push(b.dispose);
  bar.open();
  b.sessions.retainInfo('s1').set({referenceCount:1,retainedBy:{mainView:1},retainedFacets:{conversation:1}});
  const binding=b.ctx.get('uiConversation').binding('s1');
  binding.activate('chat');
  for(const entry of [at(1,'turn/start',{turn:1}),at(2,'step/start',{turn:1,step:1}),CALL,at(10,'turn/end',{turn:1})])
    b.binding.eventSource.append(entry);
  await expect.poll(()=>binding.target('chat').getSnapshot()?.nodes.turnDataSource(1,'submitted-plan').getSnapshot().length).toBe(1);
  tail.set(TAIL);
  await expect.poll(()=>document.querySelector('[data-probe-tail] [data-plan-card]')?.getAttribute('data-plan-card')).toBe('call-1');
  const card=document.querySelector('[data-plan-card]');
  const tailRow=document.querySelector('[data-probe-tail] [data-turn-tail="1"]');
  expect(tailRow.contains(card)).toBe(true);
  expect(card.closest('[data-plugin]').getAttribute('data-plugin')).toBe(plan.name);
  expect(card.textContent).toContain('Keep this plan');
  flushSync(()=>card.click());
  const layout=bar.store.getSnapshot().bySession.s1.layout;
  const tab=Object.values(layout.tabs).find(value=>value.contentId==='dsh-resource://plan/s1/call-1');
  expect(tab).toMatchObject({kind:'plan'});
  // The product sidebar tab host renders the keyed body and title entries for the opened tab.
  const record={id:'s1',store:bar.store,binding:{key:'s1',ctx:b.ctx,props:{sessionId:'s1'},hooks:{sessions:b.sessions.list},keyedHooks:{}}};
  const ctx={sidebarRight:b.ctx.get('sidebarRight'),shortcuts:b.ctx.get('shortcuts')};
  const props=title=>({record,slotHost:b.host,ctx,tab,layout,selected:true,title,
    entry:b.host.entriesOf(title?'sidebar.right.pane.tab.title':'sidebar.right.pane.tab').find(e=>e.options.key===PREVIEW_ID)});
  const bodyRoot=document.body.appendChild(document.createElement('section'));
  const titleRoot=document.body.appendChild(document.createElement('h2'));
  const body=mountComponent(SidebarTab,bodyRoot,props(false));
  const heading=mountComponent(SidebarTab,titleRoot,props(true));
  cleanups.push(async()=>{await body.destroy();await heading.destroy();});
  await expect.poll(()=>bodyRoot.querySelector('[data-plan-preview]')?.getAttribute('data-plan-preview')).toBe('call-1');
  expect(r.events).toHaveBeenCalledWith({address:{kind:'session',sessionId:'s1'}},expect.anything());
  expect(bodyRoot.querySelector('h1').textContent).toBe('Keep this plan');
  expect(bodyRoot.querySelectorAll('li')).toHaveLength(2);
  expect(titleRoot.textContent).toBe('Keep this plan');
});
