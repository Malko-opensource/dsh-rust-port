// ui-workflow-run registration: the port (app/src/workflow-run/plugin.js) loads as the Loader loads it on a real
// SlotRegistry with the product locale, a real UiSession (app/src/session-scope) over the original ui-session spec's
// Session controller bench (session-bench.js), the ui-conversation half (app/src/composer/plugin.js: the uiConversation
// service), the ui-chat half (app/src/transcript-reasoning/plugin.js: the Chat target and the 'conversation.chat.node'
// keyed slot it declares) and the carried ui-session-status client (app/src/client-modules/packages/client/
// ui-session-status: the `uiSession.sessionStatus` service and the `sessionStatus` root hook). Remotes and
// `uiWorkspace` are stubs. Durable workflow events appended to the Session's event source become a 'workflow-run' Chat
// Node through the plugin's Definition; a root probe renders that Node through the keyed slot, as the Chat flow does.
import {afterEach,expect,it,vi} from 'vitest';
import {flushSync} from 'svelte';
import RootOutlet from '../../../app/src/RootOutlet.svelte';
import {mountComponent} from '../mount.svelte.js';
import {Context} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {installProductLocale} from '../../../app/src/product-locale.js';
import {apply as sessionApply} from '../../../app/src/session-scope/index.js';
import {scopeOf} from '../../../app/src/client-modules/packages/api/session-controller/src/client/scope.js';
import * as sessionStatusModule from '../../../app/src/client-modules/packages/client/ui-session-status/src/client/index.js';
import {UiSessionStatus} from '../../../app/src/client-modules/packages/client/ui-session-status/src/client/status.js';
import {createSnapshotStore} from '../../../app/src/ported/packages/client/store/src/index.ts';
import {createSessionsBench,roots,sessionId} from './session-bench.js';
import * as conversation from '../../../app/src/composer/plugin.js';
import * as chat from '../../../app/src/transcript-reasoning/plugin.js';
import * as workflowRun from '../../../app/src/workflow-run/plugin.js';
import {workflowRunDefinition} from '../../../app/src/workflow-run/workflow-definition.js';
import WorkflowRunPanel from '../../../app/src/workflow-run/WorkflowRunPanel.svelte';
import {at} from './ui2-core-history.js';
import RootProbe from './workflow-run/root-probe.svelte';

const sessionStatus={...sessionStatusModule,name:'@deepseek-ai/dsh-client-ui-session-status'};
const cleanups=[];
afterEach(async()=>{for(const cleanup of cleanups.splice(0).reverse()) await cleanup();document.body.replaceChildren();
  for(const root of roots.splice(0)) await root.fiber.dispose?.();});
const tick=async(n=10)=>{for(let i=0;i<n;i++){await new Promise(r=>setTimeout(r));flushSync();}};

function install(ctx,module,services) {
  return ctx.plugin({name:module.name,inject:services??module.inject,apply(plugin){
    plugin.fiber.entry={options:{name:module.name+'/client'}};
    return module.apply(plugin);
  }});
}

async function bench() {
  const ctx=new Context();
  const sessions=createSessionsBench(ctx);
  sessions.sessions.scopeOf=scopeOf;
  ctx.provide('sessions',sessions.sessions);
  const statusListeners=[];
  ctx.provide('remoteAccess',{source:()=>({getSnapshot:()=>true,subscribe:()=>()=>{}}),whenAccess:()=>()=>{}});
  const sessionStatusRemote={follow:()=>({async *[Symbol.asyncIterator](){}}),mark:async()=>({ok:true})};
  ctx.provide('remote',{$mount:async()=>async()=>{},
    $on:(name,listener)=>{if(name==='api-session/status') statusListeners.push(listener);return ()=>{};},
    $stream:()=>({async *[Symbol.asyncIterator](){},dispose:async()=>{}}),sessionStatus:sessionStatusRemote,
    session:{modelCatalog:()=>new Promise(()=>{}),selectModel:async()=>({ok:true}),cancel:async()=>({ok:true}),
      prompt:async()=>({ok:true,value:{accepted:true}})}});
  ctx.provide('remote.sessionStatus',sessionStatusRemote);
  ctx.provide('configForms',{get:()=>({})});
  const openSession=vi.fn();
  ctx.provide('uiWorkspace',{openSession});
  const slots=new SlotRegistry(ctx);
  const locale=installProductLocale(ctx,{languages:['en']});
  slots.installLocale(locale);
  sessionApply(ctx);
  const binding=sessions.binding(sessionId('s1'));
  sessions.setMainView(binding.sessionId,1);
  sessions.sessions.list.update(draft=>{
    draft.ids.push('child-1');
    draft.byId['child-1']={id:'child-1',displayTitle:'worker',parentId:'s1',origin:'subagent',running:true,retainedBy:{},blank:false,updatedAt:1};
    draft.projectionsBySession['child-1']={state:'ready',error:null,values:{subagent:{mode:'one-shot',seq:0}}};
  });
  await install(ctx,sessionStatus).await?.();
  await install(ctx,conversation).await?.();
  await install(ctx,chat).await?.();
  const plugin=install(ctx,workflowRun);
  await plugin.await?.();
  const service=ctx.get('uiConversation');
  const conversationBinding=service.binding('s1');
  sessions.retainInfo('s1').set({referenceCount:1,retainedBy:{mainView:1},retainedFacets:{conversation:1}});
  conversationBinding.activate('chat');
  const chatTarget=conversationBinding.target('chat');
  const workflowNode={getSnapshot:()=>chatTarget.getSnapshot()?.nodes.values().find(node=>node.kind==='workflow-run'),
    subscribe:listener=>chatTarget.subscribe(listener)};
  slots.register({name:'root',children:{'conversation.chat.node':{kind:'keyed',scope:'session'}},
    inject:()=>({hooks:{node:workflowNode}})},RootProbe);
  const host=slots.hostFace();
  await tick();
  const target=document.body.appendChild(document.createElement('div'));
  const view=mountComponent(RootOutlet,target,{registry:host,owner:{}});
  await tick(20);
  cleanups.push(async()=>{await view.destroy();await ctx.fiber.dispose?.();});
  return {ctx,slots,plugin,binding,service,openSession,statusListeners,chatTarget};
}

it('loads on the real registry: inject list, Definition on uiConversation, keyed chat node entry and its dictionaries',async()=>{
  expect(workflowRun.inject).toEqual(['uiConversation','uiWorkspace','slots','sessions','locale','uiSession.sessionStatus']);
  const b=await bench();
  // The carried ui-session-status client loads: it provides `uiSession.sessionStatus` (status.ts:174) and the root hook.
  expect(b.ctx.get('uiSession.sessionStatus')).toBeInstanceOf(UiSessionStatus);
  expect(b.service.events.entries()).toContain(workflowRunDefinition);
  const entries=b.slots.entries('conversation.chat.node').filter(entry=>entry.options.key==='workflow-run');
  expect(entries).toHaveLength(1);
  expect(entries[0]).toMatchObject({component:WorkflowRunPanel,module:workflowRun.name,options:{key:'workflow-run'},locale:'workflowRun'});
  expect(b.ctx.get('locale').bind('workflowRun')('member.open',{name:'x'})).toBe('Open x');
  await b.plugin.dispose();
  expect(b.service.events.entries()).not.toContain(workflowRunDefinition);
  expect(b.slots.entries('conversation.chat.node').filter(entry=>entry.options.key==='workflow-run')).toEqual([]);
});

it('renders a workflow-run Chat Node from durable events in the keyed chat node slot and opens a running member',async()=>{
  const b=await bench();
  const events=[
    at(1,'turn/start',{turn:1}),
    at(2,'step/start',{turn:1,step:1}),
    at(3,'tool-workflow/run-start',{runId:'run-1',name:'audit'}),
    at(4,'tool-workflow/agent-start',{runId:'run-1',seq:1,label:'worker',phase:'Research',childId:'child-1'}),
  ];
  for(const entry of events) b.binding.eventSource.append(entry);
  await expect.poll(()=>b.chatTarget.getSnapshot()?.nodes.values().find(node=>node.kind==='workflow-run')?.data.status).toBe('running');
  await tick(10);
  const outlet=document.querySelector('[data-probe-chat] [data-slot="conversation.chat.node"]');
  expect(outlet.getAttribute('data-plugin')).toBe(workflowRun.name);
  const panel=outlet.querySelector('[data-workflow-run]');
  expect(panel.getAttribute('data-run-status')).toBe('running');
  expect(panel.textContent).toContain('audit');
  expect(panel.textContent).toContain('Research');
  // The child is listed under s1 with its subagent identity and running (session list + sessionStatus root hook).
  const member=panel.querySelector('button[aria-label="Open worker"]');
  expect(member).toBeTruthy();
  flushSync(()=>member.click());
  expect(b.openSession).toHaveBeenCalledExactlyOnceWith({parentSessionId:'s1',childSessionId:'child-1',mode:'one-shot'});
  // A status report that the child stopped (useSessionStatus over UiSessionStatus) withdraws the navigation.
  for(const listener of b.statusListeners) listener('child-1',false);
  await tick(5);
  expect(panel.querySelector('button[aria-label="Open worker"]')).toBeNull();
  // The run ends: the Node updates in place.
  b.binding.eventSource.append(at(5,'tool-workflow/agent-end',{runId:'run-1',seq:1,outcome:'completed'}));
  b.binding.eventSource.append(at(6,'tool-workflow/run-end',{runId:'run-1',stopReason:'completed'}));
  await expect.poll(()=>document.querySelector('[data-workflow-run]')?.getAttribute('data-run-status')).toBe('completed');
});
