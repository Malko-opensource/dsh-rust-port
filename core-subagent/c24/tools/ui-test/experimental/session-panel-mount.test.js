// @vitest-environment jsdom
// ui-session-panel in the product slot system: app/src/session-panel/register.js loaded as the
// '@deepseek-ai/dsh-client-ui-session-panel' plugin on a root Context with the real SlotRegistry, product locale, the
// real UiSession (app/src/session-scope) over the ui-session spec's Session bench, the product's uiResponsive service,
// and a root entry standing in for the Session header and Chat aside hosts (session-panel-host.svelte). Checks what the
// specs cannot: the toggle and the panel share the plugin's state through the product slots, the dock probe and the
// stylesheet decide what shows, the project row reads the Session's projection and list row, and unloading removes
// everything. It also runs the original spec's "shows titles and starts drags only for populated sections" cases, which
// session-panel.test.js skips, through the product's slot renderer with the original stylesheet installed in jsdom.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/session-panel-mount.test.js
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {flushSync} from 'svelte';
import {mountComponent} from '../mount.svelte.js';
import {createSessionsBench,roots,sessionId} from './session-bench.js';
import {Context} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {installProductLocale} from '../../../app/src/product-locale.js';
import {apply as sessionApply} from '../../../app/src/session-scope/index.js';
import {scopeOf} from '../../../app/src/client-modules/packages/api/session-controller/src/client/scope.js';
import {createDocumentPortal} from '../../../app/src/renderer-host.js';
import UiResponsiveService from '../../../app/src/responsive-service.js';
import RootOutlet from '../../../app/src/RootOutlet.svelte';
import * as plugin from '../../../app/src/session-panel/register.js';
import panelStyles from '../../../app/src/ported/packages/client/ui-session-panel/src/client/SessionPanel.module.css';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {en,zh} from '../../../app/src/ported/packages/client/ui-session-panel/src/client/locales.ts';
import Host from './session-panel-host.svelte';
import Probe from './session-panel-probe.svelte';

const ALLOWED={getSnapshot:()=>true,subscribe:()=>()=>{}};
const SID=sessionId('s1');
const views=[];
/** The dock probes' width; every observer reports it on observe and on `resize`. */
const room={width:1,observers:new Set()};
class RoomObserver {
  constructor(callback) { this.callback=callback; this.targets=new Set(); }
  observe(target) {
    this.targets.add(target);room.observers.add(this);
    const width=target.hasAttribute?.('data-session-panel-probe')?room.width:0;
    const size=[{inlineSize:width,blockSize:0}];
    this.callback([{target,contentRect:{width,height:0},borderBoxSize:size,contentBoxSize:size}],this);
  }
  unobserve(target) { this.targets.delete(target); }
  disconnect() { this.targets.clear(); room.observers.delete(this); }
}
const resize=(width)=>{
  room.width=width;
  for(const observer of [...room.observers]) for(const target of observer.targets)
    if(target.hasAttribute?.('data-session-panel-probe')) observer.callback([{target,contentRect:{width}}],observer);
};
beforeEach(()=>{
  room.width=1;room.observers.clear();localStorage.clear();
  vi.stubGlobal('ResizeObserver',RoomObserver);
  vi.stubGlobal('matchMedia',vi.fn(query=>({matches:query==='(prefers-reduced-motion: reduce)',addEventListener() {},removeEventListener() {}})));
});
afterEach(async()=>{
  // The outlets go before their Contexts, whose disposal withdraws the root entry they render.
  for(const view of views.splice(0)) await view.destroy();
  document.body.replaceChildren();
  document.head.querySelectorAll('style[data-session-panel-sheet]').forEach(sheet=>sheet.remove());
  await Promise.all(roots.splice(0).map(ctx=>ctx.fiber.dispose()));
  vi.unstubAllGlobals();
});
const settle=async()=>{for(let i=0;i<5;i+=1){await new Promise(resolve=>setTimeout(resolve));flushSync();}};

async function mounted({language='en'}={}) {
  const ctx=new Context();
  const bench=createSessionsBench(ctx);
  bench.sessions.scopeOf=scopeOf;
  ctx.provide('sessions',bench.sessions);
  ctx.provide('remoteAccess',{source:()=>ALLOWED});
  const slots=new SlotRegistry(ctx);
  const locale=installProductLocale(ctx,{languages:[language]});
  slots.installLocale(locale);
  sessionApply(ctx);
  const menu=vi.fn();
  const workspaces={value:{items:[]},listeners:new Set()};
  slots.provideRoot({
    props:{useDocumentPortal:()=>createDocumentPortal(document),useContextMenu:()=>({getTriggerProps:target=>({
      onContextMenu:(event)=>{event.preventDefault();menu(target);},tabIndex:0})})},
    hooks:{workspaces:{getSnapshot:()=>workspaces.value,subscribe:(listener)=>{workspaces.listeners.add(listener);return ()=>workspaces.listeners.delete(listener);}}},
    keyedHooks:{},
  });
  slots.registerFactory({name:'contextMenu.button',scope:'root'},Probe);
  const host={home:'/Users/me',isLoopback:true};
  ctx.provide('remote',{$host:host,$on:()=>()=>{}});
  await ctx.plugin(UiResponsiveService).await();
  const binding=bench.binding(SID);
  bench.setMainView(SID,1);
  slots.register({name:'root',children:{
    'conversation.session.header.utilities':{kind:'list',scope:'session'},
    'conversation.chat.aside':{kind:'single',scope:'session'},
  }},Host);
  const fiber=ctx.plugin({name:plugin.name,inject:plugin.inject,apply(scope){
    scope.fiber.entry={options:{name:plugin.name+'/client'}};
    plugin.apply(scope);
  }});
  await fiber.await();
  const target=document.body.appendChild(document.createElement('div'));
  views.push(mountComponent(RootOutlet,target,{registry:slots.hostFace(),owner:{}}));
  await settle();
  return {ctx,slots,bench,binding,fiber,menu,host,
    setWorkspaces(value){workspaces.value=value;for(const listener of [...workspaces.listeners]) listener();}};
}
const toggle=()=>document.querySelector('[data-header-host] button[data-session-panel-toggle]');
const aside=()=>document.querySelector('[data-chat-aside] aside');

it('seats the toggle first among the header utilities and the panel in the Chat aside, sharing the plugin state',async()=>{
  const h=await mounted();
  expect(toggle().id).toBe('dsh-session-panel-toggle-s1');
  expect(toggle().getAttribute('aria-expanded')).toBe('true');
  expect(toggle().getAttribute('aria-controls')).toBe('dsh-session-panel-s1');
  expect(aside().getAttribute('data-session-panel')).toBe('docked');
  expect(aside().getAttribute('aria-label')).toBe(en['panel.name']);
  expect([...aside().querySelectorAll('h2')].map(title=>title.textContent)).toEqual([en['section.environment']]);
  // The toggle flips the docking preference, which the panel follows at once (reduced motion).
  flushSync(()=>toggle().click());
  await settle();
  expect(aside()).toBeNull();
  expect(toggle().getAttribute('aria-expanded')).toBe('false');
  expect(localStorage.getItem('dsh.sessionPanel.pinned')).toContain('false');
  flushSync(()=>toggle().click());
  await settle();
  expect(aside().getAttribute('data-session-panel')).toBe('docked');
  // Without room the panel hides; the toggle opens it as an overlay that Escape closes.
  resize(0);
  await settle();
  expect(aside()).toBeNull();
  flushSync(()=>toggle().click());
  await settle();
  expect(aside().getAttribute('data-session-panel')).toBe('overlay');
  flushSync(()=>document.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true})));
  await settle();
  expect(aside()).toBeNull();
  // Room returns while the overlay is open: it docks instead.
  flushSync(()=>toggle().click());
  await settle();
  resize(1);
  await settle();
  expect(aside().getAttribute('data-session-panel')).toBe('docked');
});

it('names the working folder from the Session projection, its creation directory, or the listing Workspace, and opens the directory menu',async()=>{
  const h=await mounted({language:'zh'});
  const project=()=>document.querySelector('[data-session-panel-project]');
  expect(project()).toBeNull();
  h.setWorkspaces({items:[{path:'/srv',sessionIds:[SID]}]});
  await settle();
  expect(project().querySelector('[data-row-part="content"]').textContent).toBe('srv/');
  h.bench.list.update((draft)=>{draft.byId[SID].cwd='/Users/me/projects/app';});
  await settle();
  expect(project().querySelector('[data-row-part="content"]').textContent).toBe('app~/projects');
  h.binding.session.projections.faceOf('workingDirectory').set('/Users/me/projects/app/.worktrees/fix');
  await settle();
  expect(project().querySelector('[data-row-part="content"]').textContent).toBe('fix~/projects/app/.worktrees');
  // The More button is the context-menu Factory with the directory target and the row's label.
  expect(project().querySelector('[data-row-part="menu"]').textContent).toBe('');
  project().dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true}));
  expect(h.menu).toHaveBeenCalledWith({kind:'directory',value:{sessionId:SID,path:'/Users/me/projects/app/.worktrees/fix'}});
  expect(aside().getAttribute('aria-label')).toBe(zh['panel.name']);
});

it('orders registered sections after Environment, moves one by its title row, and follows the locale',async()=>{
  const h=await mounted();
  const dispose=[
    h.slots.register({name:'conversation.session.panel.section',id:'subagents',order:200,label:'Subagents',inject:()=>({content:'element'})},Probe),
    h.slots.register({name:'conversation.session.panel.section',id:'jobs',order:300,label:'Jobs',inject:()=>({content:'element'})},Probe),
    h.slots.register({name:'conversation.session.panel.section.actions',key:'jobs',inject:()=>({content:'count'})},Probe),
  ];
  await settle();
  const ids=()=>[...aside().querySelectorAll('section')].map(section=>section.dataset.sessionPanelSection);
  expect(ids()).toEqual(['environment','subagents','jobs']);
  expect(aside().querySelector('[data-session-panel-section="jobs"] b').textContent).toBe('Count');
  expect(aside().querySelector('[data-session-panel-section="jobs"] [data-session-panel-grip]')).not.toBeNull();
  expect(aside().querySelector('[data-session-panel-section="environment"] [data-session-panel-grip]')).toBeNull();
  const face=h.slots.entries('conversation.chat.aside')[0].inject(SID);
  face.moveSection('jobs','subagents','before');
  await settle();
  expect(ids()).toEqual(['environment','jobs','subagents']);
  expect(JSON.parse(localStorage.getItem('dsh.sessionPanel.sectionOrder'))).toEqual(['environment','jobs','subagents']);
  h.ctx.locale.setLocale('zh');
  await settle();
  expect(aside().querySelector('h2').textContent).toBe(zh['section.environment']);
  for(const off of dispose) off();
  await settle();
  expect(ids()).toEqual(['environment']);
});

it('registers the fold and details Factories and removes every contribution on unload',async()=>{
  const h=await mounted();
  expect(h.slots.snapshot('factory:conversation.session.panel.fold')).toHaveLength(1);
  expect(h.slots.snapshot('factory:conversation.session.panel.details')).toHaveLength(1);
  await h.fiber.dispose();
  await settle();
  expect(toggle()).toBeNull();
  expect(aside()).toBeNull();
  expect(document.querySelector('[data-session-panel-probe]')).toBeNull();
  for(const slot of ['conversation.session.header.utilities','conversation.chat.aside','conversation.session.panel.section','conversation.session.panel.environment.row'])
    expect(h.slots.entries(slot)).toHaveLength(0);
  expect(h.slots.snapshot('factory:conversation.session.panel.fold')).toHaveLength(0);
});

// The original spec's case (components.client.spec.tsx, "shows titles and starts drags only for populated sections"),
// through the product renderer: the sections register with labels, since the roster here is the plugin's own; the
// spec's unregistered "missing" section has no counterpart in a roster of registrations.
it.each([
  {rows:'absent',movable:false,shown:['text']},
  {rows:'empty',movable:false,shown:['text']},
  {rows:'folder',movable:false,shown:['environment','text']},
  {rows:'folder',movable:true,shown:['environment','text','zero','element']},
  {rows:'text fallback',movable:false,shown:['environment','text']},
])('shows titles and starts drags only for populated sections (rows: $rows, reorder: $movable)',async({rows:content,movable,shown:ids})=>{
  const sheet=document.createElement('style');
  sheet.dataset.sessionPanelSheet='';
  sheet.textContent=readFileSync(resolve(process.cwd(),'app/src/ported/packages/client/ui-session-panel/src/client/SessionPanel.module.css'),'utf8')
    .replace(/\/\*[\s\S]*?\*\//g,'').replaceAll(':global(',':is(').replace(/'[^']*'|"[^"]*"|\.([a-zA-Z][\w-]*)/g,(token,local)=>
      local===undefined?token:`.${panelStyles[local]}`);
  document.head.append(sheet);
  const h=await mounted();
  const body='conversation.session.panel.section';
  const rows='conversation.session.panel.environment.row';
  // A lower priority shadows the plugin's Environment section, as the spec registers its own in place of it; its rows
  // slot has no entries (the plugin's project row is in the plugin's own rows slot), so the fallback text shows.
  // The plugin's project row renders nothing here (no directory is known), so 'absent' and 'empty' differ only in it.
  if(content==='text fallback') h.slots.register({name:body,id:'environment',order:0,priority:-1,label:'environment',
    children:{'test.environment.rows':{kind:'list',scope:'session'}},inject:()=>({rows:'test.environment.rows'})},Probe);
  if(content==='empty' || content==='folder') {
    h.slots.register({name:rows,id:'a',order:1},Probe);
    h.slots.register({name:rows,id:'b',order:2},Probe);
  }
  if(content==='folder') h.slots.register({name:rows,id:'folder',order:3,inject:()=>({content:'element'})},Probe);
  h.slots.register({name:body,id:'jobs',order:10,label:'jobs'},Probe);
  h.slots.register({name:'conversation.session.panel.section.actions',key:'jobs',inject:()=>({content:'count'})},Probe);
  h.slots.register({name:body,id:'text',order:20,label:'text',inject:()=>({content:'text'})},Probe);
  if(movable) {
    h.slots.register({name:body,id:'zero',order:30,label:'zero',inject:()=>({content:'zero'})},Probe);
    h.slots.register({name:body,id:'element',order:40,label:'element',inject:()=>({content:'element'})},Probe);
  }
  await settle();
  const shown=[...aside().querySelectorAll('section')].filter(section=>getComputedStyle(section).display!=='none');
  expect(shown.map(section=>section.dataset.sessionPanelSection)).toEqual(ids);
  const head=aside().querySelector('[data-session-panel-section="text"]').firstElementChild;
  const start=new Event('dragstart',{bubbles:true,cancelable:true});
  Object.defineProperty(start,'dataTransfer',{value:{setData:vi.fn(),setDragImage:vi.fn(),effectAllowed:'',dropEffect:''}});
  flushSync(()=>head.dispatchEvent(start));
  expect(start.defaultPrevented).toBe(!movable);
  flushSync(()=>head.dispatchEvent(new Event('dragend',{bubbles:true})));
});
