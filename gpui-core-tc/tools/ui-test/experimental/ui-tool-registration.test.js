// ui-tool registration: the port's plugin entry (app/src/tool/plugin.js) loads on a real product SlotRegistry with the
// product locale, a real UiSession (app/src/session-scope) over the original ui-session spec's Session controller bench
// (session-bench.js), the ui-conversation half (app/src/composer/plugin.js, which provides `uiConversation`) and the
// ui-chat half (app/src/transcript-reasoning/plugin.js), installed as the Loader installs plugins. A root probe stands in
// for the Chat view's node calls: it renders `tool-call` Chat nodes through the keyed `conversation.chat.node` slot as the
// transcript does. Checks: the registrations (slot, key, locale, children, order of the atomic views as in apply.ts), the
// nesting of the rendered outlets (chat node -> Tool tree -> keyed toolview or GenericToolCard fallback), and that the
// injected and standard props reach the rows (hostInfo home, resolveFilePath + Session for the file menu, useSessions cwd,
// uiConversation todo history, userQuestions projection, userQuestionPanels).
import {afterEach,expect,it} from 'vitest';
import {flushSync} from 'svelte';
import {writable} from 'svelte/store';
import RootOutlet from '../../../app/src/RootOutlet.svelte';
import {mountComponent} from '../mount.svelte.js';
import {Context} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {installProductLocale} from '../../../app/src/product-locale.js';
import {apply as sessionApply} from '../../../app/src/session-scope/index.js';
import {scopeOf} from '../../../app/src/client-modules/packages/api/session-controller/src/client/scope.js';
import {createContextMenuBindings} from '../../../app/src/client-modules/packages/client/ui-context-menu/src/client/trigger.js';
import {createSessionsBench,roots,sessionId} from './session-bench.js';
import {createConversationSession} from '../../../app/src/composer/conversation-session.js';
import {stubConfigForm} from '../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/config-form.ts';
import * as conversation from '../../../app/src/composer/plugin.js';
import * as chat from '../../../app/src/transcript-reasoning/plugin.js';
import * as tool from '../../../app/src/tool/plugin.js';
import ToolCallTree from '../../../app/src/tool/ToolCallTree.svelte';
import RootProbe from './ui-tool/RootProbe.svelte';
import {readSettled,result,started,text} from './ui-tool/kit.js';

const cleanups=[];
afterEach(async()=>{for(const cleanup of cleanups.splice(0).reverse()) await cleanup();document.body.replaceChildren();
  for(const root of roots.splice(0)) await root.fiber.dispose?.();});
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
function install(ctx,module) {
  return ctx.plugin({name:module.name,inject:module.inject,apply(plugin){
    plugin.fiber.entry={options:{name:module.name+'/client'}};
    return module.apply(plugin);
  }});
}
const node=(root)=>({key:'tool:'+root.callId,kind:'tool-call',id:root.callId,target:'chat',anchorSeq:2,location:{kind:'session'},visibility:'visible',data:{root}});

async function bench(roots_=[],{panels,menus=[],sessionCwd='/work'}={}) {
  const ctx=new Context();
  const sessions=createSessionsBench(ctx);
  sessions.sessions.scopeOf=scopeOf;
  ctx.provide('sessions',sessions.sessions);
  ctx.provide('remoteAccess',{source:()=>({getSnapshot:()=>true,subscribe:()=>()=>{}})});
  let host={home:'/home/me',isLoopback:true};
  ctx.provide('remote',{get $host(){return host;},$mount:async()=>async()=>{},$on:()=>()=>{},$stream:()=>idleStream(),
    session:{modelCatalog:()=>new Promise(()=>{}),follow:()=>idleStream(),page:async()=>({ok:true,value:{entries:[],hasMore:false}})}});
  ctx.provide('configForms',{get:()=>stubConfigForm().scope});
  if(panels) ctx.provide('userQuestionPanels',panels);
  const slots=new SlotRegistry(ctx);
  const locale=installProductLocale(ctx,{languages:['en']});
  slots.installLocale(locale);
  sessionApply(ctx);
  const bindings=createContextMenuBindings(target=>menus.push(target),()=>true);
  slots.provideRoot({hooks:{},keyedHooks:{},props:{useContextMenu:()=>bindings}});
  const binding=sessions.binding(sessionId('s1'));
  sessions.setMainView(binding.sessionId,1);
  sessions.sessions.list.update(draft=>{draft.byId.s1={...draft.byId.s1,cwd:sessionCwd};});
  const unpublish=createConversationSession({sessionId:'s1',draft:draftStore()}).publish();
  await install(ctx,conversation).await?.();
  await install(ctx,chat).await?.();
  await install(ctx,tool).await?.();
  const opened=[];const inspected=[];
  slots.register({name:'root',locale:chat.NS,children:{'conversation.chat.node':{kind:'keyed',scope:'session'}},
    inject:()=>({nodes:roots_.map(node),owner:{cwd:'/work',openFile:(path,options)=>opened.push([path,options]),
      inspectCall:callId=>inspected.push(callId),loadImage:()=>Promise.reject(new Error('unused'))}})},RootProbe);
  const hostFace=slots.hostFace();
  await tick();
  const target=document.body.appendChild(document.createElement('div'));
  const view=mountComponent(RootOutlet,target,{registry:hostFace,owner:{}});
  await tick(20);
  cleanups.push(async()=>{await view.destroy();unpublish();await ctx.fiber.dispose?.();});
  return {ctx,slots,hostFace,binding,sessions,opened,inspected,menus,setHost:next=>{host=next;ctx.emit('connection/reset');}};
}
const outlet=(name,root=document)=>root.querySelector(`[data-slot="${name}"]`);

it('registers the tool-call Chat node and the atomic Tool views in the original order, keys and children',async()=>{
  const b=await bench();
  const [tree]=b.hostFace.entriesOf('conversation.chat.node').filter(entry=>entry.options.key==='tool-call');
  expect(tree).toMatchObject({module:tool.name,component:ToolCallTree,locale:'conversation',
    children:{'tool.call.toolview':{kind:'keyed',scope:'session'}}});
  const views=b.hostFace.entriesOf('tool.call.toolview');
  // apply.ts:51-61 plugin order; each registrant's keys in its own order (details-row.tsx:105-146 and the others).
  expect(views.map(entry=>entry.options.key)).toEqual(['bash','read','read_image','document_render','document_convert','document_recalculate',
    'office_render','office_convert','office_recalculate','apply_patch','edit','write','grep','glob','run_code','cua_run_code','web_search',
    'web_fetch','todo_write','create_goal','get_goal','update_goal','schedule_create','schedule_list','schedule_view','schedule_edit',
    'schedule_delete','schedule_update','cordis_inspect','cordis_inspect_list','cordis_inspect_query','cordis_inspect_self','workflow','ralph',
    'session_event_read','session_event_search','session_event_trace','session_search','session_trace','list_subagent_models','subagent',
    'subagent_fork','list_agents','send_message','session_send_message','interrupt_agent','job_list','job_output','job_kill','terminal_open',
    'terminal_read','terminal_list','terminal_signal','terminal_close','lsp','spawn_teammate','team_task_create','team_task_get',
    'team_task_update','team_task_list','wait_agent','ask_user_question']);
  expect(views.every(entry=>entry.locale==='conversation')).toBe(true);
  expect(views.find(entry=>entry.options.key==='read_image').children).toEqual({'tool.call.images':{kind:'single',scope:'session'}});
  // The file-path inject resolves against the live Session directory (file-menu.ts) for the claiming rows.
  for(const key of ['read','read_image','document_render','apply_patch','edit','write'])
    expect(views.find(entry=>entry.options.key===key).inject('s1').resolveFilePath('a.ts')).toBe('/work/a.ts');
});

it('renders a claimed call inside the chat node outlet through the keyed toolview outlet, with the file menu bound to the Session',async()=>{
  const b=await bench([readSettled()]);
  const probe=document.querySelector('[data-probe-node="tool:c1"]');
  const chatNode=outlet('conversation.chat.node',probe);
  expect(chatNode.getAttribute('data-plugin')).toBe(tool.name);
  const view=outlet('tool.call.toolview',chatNode);
  expect(view.getAttribute('data-plugin')).toBe(tool.name);
  const row=view.querySelector('[data-tool="read"]');
  expect(row.getAttribute('data-state')).toBe('ok');
  expect(chatNode.querySelector('[data-chat-call-id="c1"]').contains(row)).toBe(true);
  const link=row.querySelector('[class*="_fileLink_"]');
  expect(link.textContent).toBe('src/a.ts');
  flushSync(()=>link.click());
  expect(b.opened).toEqual([['src/a.ts',{line:41}]]);
  flushSync(()=>link.dispatchEvent(new KeyboardEvent('keydown',{key:'ContextMenu',bubbles:true,cancelable:true})));
  expect(b.menus).toEqual([{kind:'file',value:{sessionId:'s1',path:'/work/src/a.ts',line:41}}]);
  // Open the row: its read card renders, and the Inspect pill calls the owner's inspectCall with the call id.
  flushSync(()=>row.querySelector('[data-disclosure-row]').click());
  await tick();
  expect(row.querySelector('[class*="_readBody_"]')).toBeTruthy();
  flushSync(()=>row.querySelector('[class*="_button_"]').click());
  expect(b.inspected).toEqual(['c1']);
});

it('an unclaimed call renders GenericToolCard as the toolview fallback; the Host home follows connection/reset',async()=>{
  const b=await bench([result('custom_tool',{path:'/home/me/notes/x.md'},{content:text('out')}),result('read',{file_path:'/home/me/a.txt'},{callId:'c2'})]);
  const first=document.querySelector('[data-probe-node="tool:c1"]');
  const fallback=outlet('tool.call.toolview',first);
  expect(fallback.getAttribute('data-plugin')).toBe(tool.name);
  expect(fallback.querySelector('[data-tool="custom_tool"][data-variant="others"]')).toBeTruthy();
  const second=document.querySelector('[data-probe-node="tool:c2"] [data-tool="read"]');
  expect(second.textContent).toContain('~/a.txt');
  b.setHost({home:'/elsewhere',isLoopback:true});
  await tick();
  expect(document.querySelector('[data-probe-node="tool:c2"] [data-tool="read"]').textContent).toContain('/home/me/a.txt');
});

it('Session-scoped views read the real Session sources: bash cwd from the Session list, todo history from uiConversation, answerable questions from the userQuestions projection',async()=>{
  const revealed=[];
  const b=await bench([
    started('bash',{command:'ls',description:'List'}),
    result('todo_write',{todos:[{content:'A',status:'in_progress'},{content:'B',status:'pending'}]},{callId:'c2',content:text('ok')}),
    started('ask_user_question',{questions:[{id:'q',question:'Q?'}]},{callId:'c3'}),
  ],{panels:{reveal:(session,callId)=>{revealed.push([session,callId]);return true;},review:()=>false}});
  expect(document.querySelector('[data-probe-node="tool:c1"] [data-sample="bash"]').getAttribute('data-state')).toBe('running');
  expect(document.querySelector('[data-probe-node="tool:c2"] [data-tool="todo_write"]').textContent).toContain('A');
  const ask=()=>document.querySelector('[data-probe-node="tool:c3"] [data-tool="ask_user_question"]');
  expect(ask().querySelector('button[class*="_panelButton_"]')).toBeNull();
  b.binding.session.projections.faceOf('userQuestions').set({active:[{callId:'c3'}],settled:[]});
  await tick();
  const button=ask().querySelector('button[class*="_panelButton_"]');
  expect(button).toBeTruthy();
  flushSync(()=>button.click());
  expect(revealed).toEqual([['s1','c3']]);
});

it('the bash row resolves its working directory from the Session list (not the owner cwd), and the todo row diffs against the prior plan from the Session events',async()=>{
  const todos=[{content:'A',status:'completed'},{content:'B',status:'in_progress'},{content:'C',status:'pending'}];
  const b=await bench([
    result('bash',{command:'ls',description:'List'},{content:text('a.txt\n[exit code: 0]')}),
    result('todo_write',{todos},{callId:'c2',content:text('ok')}),
  ],{sessionCwd:'/session/sessdir'});
  const bash=()=>document.querySelector('[data-probe-node="tool:c1"] [data-sample="bash"]');
  flushSync(()=>bash().click());
  await tick();
  // terminal-card-model.ts: a settled top-level shell call without a recorded cwd shows the live Session directory
  // (its last segment), not the owner's /work.
  const card=bash().closest('[data-probe-node]');
  expect(card.textContent).toContain('sessdir');
  expect(card.textContent).not.toContain('work');
  const todo=()=>document.querySelector('[data-probe-node="tool:c2"] [data-tool="todo_write"]');
  const before=todo().textContent;
  // A todo/write before the call is the baseline the tool-todo-history view hands the row (todo-history.ts).
  const entry=(seq,type,data)=>({type:'event',event:{seq,time:1000+seq,type,data}});
  // The Conversation folds Session events only while a view retains its `conversation` facet (ui-conversation assembly).
  b.sessions.sessions.retainInfo('s1').set({referenceCount:1,retainedBy:{mainView:1},retainedFacets:{conversation:1}});
  b.binding.eventSource.replace([entry(5,'todo/write',{todos:[{content:'A',status:'in_progress'},{content:'D',status:'pending'}]}),
    entry(10,'tool/call',{callId:'c2',name:'todo_write',arguments:JSON.stringify({todos}),turn:1,step:1})],false);
  await tick();
  expect(todo().textContent).not.toBe(before);
  expect(todo().textContent).toMatch(/added/);
});
