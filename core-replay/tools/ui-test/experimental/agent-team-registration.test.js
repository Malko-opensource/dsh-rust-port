// ui-agent-team registration: the plugin (app/src/agent-team/index.js) loads on a real product SlotRegistry with the
// product locale, a real UiSession (app/src/session-scope) over the original ui-session spec's Session bench
// (session-bench.js) and the product layout plugin (shell-views/layout-plugin.js: the AppFrame root that declares and
// renders 'shell.overlay'). The overlay renders in the real AppFrame overlay layer. The product has no owner for the
// Session panel sections, the Chat command view or the model menu seat, so a fixture entry (agent-team/HostProbe.svelte,
// the AppFrame's 'shell.bottom') declares them as the original owners do and renders them through the product
// dispatcher over the main Session's real binding; the test checks the entries' registration options against the
// original mount.ts and that each renders there with the Session's own hooks.
import {afterEach,expect,it} from 'vitest';
import {flushSync} from 'svelte';
import RootOutlet from '../../../app/src/RootOutlet.svelte';
import {mountComponent} from '../mount.svelte.js';
import {Context} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {resolveSlotLabel} from '../../../app/src/client-modules/packages/client/ui-slots/src/client/index.js';
import {installProductLocale} from '../../../app/src/product-locale.js';
import {apply as sessionApply} from '../../../app/src/session-scope/index.js';
import {scopeOf} from '../../../app/src/client-modules/packages/api/session-controller/src/client/scope.js';
import {createSessionsBench,roots,sessionId} from './session-bench.js';
import * as layoutModule from '../../../app/src/shell-views/layout-plugin.js';
import * as agentTeamModule from '../../../app/src/agent-team/index.js';
import TeamBoard from '../../../app/src/agent-team/TeamBoard.svelte';
import TeamProgress from '../../../app/src/agent-team/TeamProgress.svelte';
import TeamCommandRow from '../../../app/src/agent-team/TeamCommandRow.svelte';
import TeamDisableConfirmation from '../../../app/src/agent-team/TeamDisableConfirmation.svelte';
import TeamModeToggle from '../../../app/src/agent-team/TeamModeToggle.svelte';
import TeamModePane from '../../../app/src/agent-team/TeamModePane.svelte';
import HostProbe from './agent-team/HostProbe.svelte';
import ModelSeatProbe from './agent-team/ModelSeatProbe.svelte';
import {en} from '../../../app/src/ported/packages/client/ui-agent-team/src/client/locales.ts';

// The Loader names client modules from their catalog rows.
const agentTeam={...agentTeamModule,name:'@deepseek-ai/dsh-client-ui-agent-team'};
const layout={...layoutModule,name:'@deepseek-ai/dsh-client-ui-layout'};
const cleanups=[];
const errors=[];
// jsdom has no ResizeObserver; the AppFrame observes its own width.
if(typeof globalThis.ResizeObserver==='undefined') globalThis.ResizeObserver=class{observe(){}unobserve(){}disconnect(){}};
afterEach(async()=>{expect(errors.splice(0)).toEqual([]);for(const cleanup of cleanups.splice(0).reverse()) await cleanup();document.body.replaceChildren();for(const root of roots.splice(0)) await root.fiber.dispose?.();});
const tick=async(n=10)=>{for(let i=0;i<n;i++){await new Promise(r=>setTimeout(r));flushSync();}};
function install(ctx,module) {
  return ctx.plugin({name:module.name,inject:module.inject,apply(plugin){
    plugin.fiber.entry={options:{name:module.name+'/client'}};
    return module.apply(plugin);
  }});
}

async function bench({withRemote=true}={}) {
  const ctx=new Context();
  const sessions=createSessionsBench(ctx);
  sessions.sessions.scopeOf=scopeOf;
  ctx.provide('sessions',sessions.sessions);
  ctx.provide('remoteAccess',{source:()=>({getSnapshot:()=>true,subscribe:()=>()=>{}})});
  const calls=[],log=[];
  const agentTeams={setEnabled:async(id,enabled)=>{calls.push([id,enabled]);return {ok:true,value:undefined};}};
  if(withRemote) {
    ctx.provide('remote',{$on:()=>()=>{},$mount:async()=>async()=>{},agentTeams});
    ctx.provide('remote.agentTeams',agentTeams);
  }
  ctx.provide('theme',{getTheme:()=>({preference:'light',active:{colorScheme:'light',tokens:{}},fontSizes:{},fontFamilies:{}}),subscribe:()=>()=>{}});
  ctx.provide('shortcuts',{register:()=>()=>{}});
  const slots=new SlotRegistry(ctx);
  const locale=installProductLocale(ctx,{languages:['en']});
  slots.installLocale(locale);
  sessionApply(ctx);
  const binding=sessions.binding(sessionId('s1'));
  sessions.setMainView(binding.sessionId,1);
  binding.session.projections.faceOf('agentTeam').set({enabled:true,tasks:[
    {id:'t1',revision:1,subject:'Implement runtime',description:'Build it',status:'in_progress',ownerName:'lead',blockedBy:[],writeScopes:[],ready:true,writeScopeWarnings:[]},
    {id:'t2',revision:1,subject:'Review',description:'',status:'completed',ownerName:'worker',blockedBy:[],writeScopes:[],ready:true,writeScopeWarnings:[]}]});
  binding.session.projections.faceOf('modelSelection').set({lastUsed:{provider:'mock',model:'mock'},next:{provider:'mock',model:'mock'}});
  await install(ctx,layout).await?.();
  const fiber=install(ctx,agentTeam);
  await fiber.await?.();
  const node={kind:'command',seq:1,time:1,commandId:'c1',name:'team',args:'on',outcome:{kind:'error',text:'Save failed\nmore'}};
  slots.register({name:'shell.bottom',children:{
    'conversation.session.panel.section':{kind:'list',scope:'session'},
    'conversation.session.panel.section.actions':{kind:'keyed',scope:'session'},
    'conversation.chat.commandview':{kind:'keyed',scope:'session'},
    'conversation.input.model':{kind:'single',scope:'session'},
  },inject:()=>({node})},HostProbe);
  slots.register({name:'conversation.input.model',children:{
    'conversation.input.model.options':{kind:'list',scope:'session'},
    'conversation.input.model.pane':{kind:'keyed',scope:'session'},
  },inject:()=>({log})},ModelSeatProbe);
  const host={...slots.hostFace()};
  const report=host.reportEntryError;
  // Slot entry failures (the product renders an error anchor instead) fail the test.
  host.reportEntryError=(key,entry,error,info)=>{errors.push([key,error]);report(key,entry,error,info);};
  await tick();
  const target=document.body.appendChild(document.createElement('div'));
  const view=mountComponent(RootOutlet,target,{registry:host,owner:{}});
  await tick(20);
  const dispose=async()=>{await view.destroy();await ctx.fiber.dispose?.();};
  cleanups.push(dispose);
  return {ctx,slots,binding,calls,log,fiber,target};
}
const entryOf=(slots,name,component)=>slots.entries(name).find(entry=>entry.component===component);
const click=node=>{flushSync(()=>node.click());};

it('registers the original entries on the product registry and renders each with the main Session binding',async()=>{
  const b=await bench();
  expect(agentTeam.inject).toEqual(['slots','locale']);
  // Registration options (original mount.ts:38-87).
  const section=entryOf(b.slots,'conversation.session.panel.section',TeamBoard);
  expect(section.options).toMatchObject({id:'shared-tasks',order:250});
  expect(section.locale).toBe('agent-team');
  expect(section.inject).toBeUndefined();
  expect(resolveSlotLabel(section.options.label)).toBe(en.tasks);
  expect(entryOf(b.slots,'conversation.session.panel.section.actions',TeamProgress)).toMatchObject({options:{key:'shared-tasks'},locale:'agent-team'});
  expect(entryOf(b.slots,'conversation.chat.commandview',TeamCommandRow)).toMatchObject({options:{key:'team'},locale:'agent-team'});
  expect(entryOf(b.slots,'shell.overlay',TeamDisableConfirmation)).toMatchObject({options:{id:'agent-team.disable'},locale:'agent-team'});
  expect(entryOf(b.slots,'conversation.input.model.options',TeamModeToggle)).toMatchObject({options:{id:'agent-team'},locale:'agent-team'});
  expect(entryOf(b.slots,'conversation.input.model.pane',TeamModePane)).toMatchObject({options:{key:'agent-team'},locale:'agent-team'});
  const module=agentTeam.name;
  // Session panel section and its progress, from the Session's own `agentTeam` projection.
  const panel=b.target.querySelector('[data-probe-panel]');
  const board=panel.querySelector('[data-team-panel]');
  expect(board.closest(`[data-plugin="${module}"]`)).not.toBeNull();
  expect([...board.querySelectorAll('[data-team-task]')].map(item=>item.getAttribute('data-team-task'))).toEqual(['t1','t2']);
  expect(panel.querySelector('[data-probe-actions]').textContent).toBe('1 completed · 1 in progress');
  // The Chat command view: the recorded failure, expandable.
  const command=b.target.querySelector('[data-probe-chat] [data-team-command]');
  expect(command.closest(`[data-plugin="${module}"]`)).not.toBeNull();
  expect(command.getAttribute('data-state')).toBe('error');
  expect(command.textContent).toContain(en['command.title']);
  // Model seat: the summary opens the pane through the owner; the pane switch, after a recorded model request,
  // dismisses the menu and opens the confirmation in the product AppFrame's overlay layer.
  const summary=b.target.querySelector('[data-probe-options] [data-model-menu-pane="agent-team"]');
  expect(summary.textContent).toBe(en['command.title']+en['mode.on']);
  click(summary);
  expect(b.log).toEqual([['openPane',{key:'agent-team',title:en['command.title']}]]);
  const overlay=b.target.querySelector('[data-shell-overlay]');
  expect(overlay).not.toBeNull();
  expect(document.querySelector('[role="dialog"]')).toBeNull();
  click(b.target.querySelector('[data-probe-pane] [role="switch"]'));
  await tick();
  expect(b.log.slice(1)).toEqual([['dismiss']]);
  const dialog=document.querySelector('[role="dialog"]');
  expect(dialog.getAttribute('aria-label')).toBe(en['disable.title']);
  // The Modal portals to <body>; its home is the AppFrame overlay layer, inside the plugin's overlay entry.
  const anchor=overlay.querySelector(`[data-plugin="${module}"]`);
  expect(anchor).not.toBeNull();
  click([...dialog.querySelectorAll('button')].find(button=>button.textContent===en['disable.confirm']));
  await tick();
  expect(b.calls).toEqual([['s1',false]]);
  expect(document.querySelector('[role="dialog"]')).toBeNull();
});

it('withdraws every entry with the plugin, and the model menu entries without the agentTeams Remote',async()=>{
  const b=await bench({withRemote:false});
  expect(entryOf(b.slots,'conversation.session.panel.section',TeamBoard)).toBeDefined();
  expect(entryOf(b.slots,'conversation.input.model.options',TeamModeToggle)).toBeUndefined();
  expect(entryOf(b.slots,'shell.overlay',TeamDisableConfirmation)).toBeUndefined();
  expect(b.target.querySelector('[data-probe-options] [data-model-menu-pane]')).toBeNull();
  await b.fiber.dispose();
  await tick();
  for(const [name,component] of [['conversation.session.panel.section',TeamBoard],['conversation.session.panel.section.actions',TeamProgress],
    ['conversation.chat.commandview',TeamCommandRow]]) expect(entryOf(b.slots,name,component)).toBeUndefined();
  expect(b.target.querySelector('[data-team-panel]')).toBeNull();
  expect(b.target.querySelector('[data-team-command]')).toBeNull();
});
