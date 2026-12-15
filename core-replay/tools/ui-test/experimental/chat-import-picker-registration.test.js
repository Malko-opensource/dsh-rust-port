// Product registration of the `workspace.picker` Factory (app/src/workspace-picker/plugin.js) as another plugin
// renders it: the experimental deepseek-chat-import plugin's ImportDialog calls renderFactorySlot('workspace.picker')
// and renders the request through FactoryOutlet. Everything runs on the product's real slot system — a cordis
// Context with a SlotRegistry, the product locale (with the `workspace` dictionaries the desktop shell registers,
// desktop-services.js:16) and the real WorkspaceController as the `workspaces` service — into which the picker
// plugin, the chat-import register.js, and a probe directory-flow plugin (as in the original
// workspace-picker-factory.client.spec.tsx) are installed as cordis plugins. A root probe declares the sidebar's
// `sidebar.session.action` HOC seat the import action wraps. Then the import dialog opens, the real product
// WorkspacePickerFactory renders inside it, and its picks (an existing Workspace, and one created through the
// directory flow) reach chat-import's own workspace field. A FactoryOutlet rendered from a root-scope entry resolves
// its binding through the `session-maybe` scope adapter (factory-scope.js currentFactoryBinding, as the original
// ui-renderer bindings.tsx:198), which only the session scope installs: the product has no `sessions` service yet, so
// the bench installs the real session scope (app/src/session-scope/index.js apply) over the original ui-session
// spec's Session controller bench (session-bench.js createSessionsBench), as the shared brief prescribes.
import {afterEach,expect,it} from 'vitest';
import {flushSync} from 'svelte';
import RootOutlet from '../../../app/src/RootOutlet.svelte';
import {mountComponent} from '../mount.svelte.js';
import {Context} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {installProductLocale} from '../../../app/src/product-locale.js';
import {createSnapshotStore} from '../../../app/src/ported/packages/client/store/src/client/index.ts';
import {WorkspaceController} from '../../../app/src/workspace-controller.js';
import * as workspaceWords from '../../../app/src/ported/packages/client/ui-workspace/src/client/locales.ts';
import {en as importEn} from '../../../app/src/ported/packages/experimental/deepseek-chat-import/src/client/locales.ts';
import * as pickerPlugin from '../../../app/src/workspace-picker/plugin.js';
import WorkspacePickerFactory from '../../../app/src/workspace-picker/WorkspacePickerFactory.svelte';
import * as chatImport from '../../../app/src/experimental/deepseek-chat-import/register.js';
import RootProbe from './chat-import-root-probe.svelte';
import ProbeFlow from './workspace-picker-flow-probe.svelte';
import * as sessionScope from '../../../app/src/session-scope/index.js';
import {createSessionsBench,roots} from './session-bench.js';

afterEach(async()=>{document.body.replaceChildren();for(const root of roots.splice(0)) await root.fiber.dispose?.();});

const ADD=workspaceWords.en['menu.addWorkspace'];
const view=(workspaceId,title,path)=>({workspaceId,title,path,sessionIds:[],createdAt:'2026-01-01T00:00:00.000Z',updatedAt:'2026-01-01T00:00:00.000Z'});
const tick=async(n=10)=>{for(let i=0;i<n;i++){await new Promise(r=>setTimeout(r));flushSync();}};

/** Install a plugin module the way the Loader names it (the registry reads the module id from the fiber entry). */
function install(ctx,module) {
  ctx.plugin({name:module.name,inject:module.inject,apply(plugin){
    plugin.fiber.entry={options:{name:module.name+'/client'}};
    return module.apply(plugin);
  }});
}

async function bench({withFlow=true}={}) {
  const ctx=new Context();
  const slots=new SlotRegistry(ctx);
  const locale=installProductLocale(ctx,{languages:['en']});
  slots.installLocale(locale);
  ctx.effect(()=>locale.register('workspace',workspaceWords),'workspace: dictionaries');
  // The Client Workspace model the WorkspaceController wraps: a live list plus a create command whose answer the
  // test settles (the desktop list is createWorkspaceList(), backed by IPC).
  const list=createSnapshotStore({items:[view('w-alpha','Alpha','/projects/alpha')],archivedSessionIds:[],pinnedSessionIds:[],
    state:'idle',phase:'ready',error:null});
  const creates=[];
  const model={getSnapshot:list.getSnapshot,subscribe:list.subscribe,create:input=>new Promise(resolve=>{creates.push({input,resolve});})};
  new WorkspaceController(ctx,model);
  // chat-import's services: the generated Remote mount, its namespace, and the session list it refreshes.
  ctx.provide('remote',{$mount:async()=>async()=>{}});
  ctx.provide('remote.deepseekChatImport',{limits:async()=>({ok:true,value:{maxUploadBytes:1<<20}})});
  const sessions=createSessionsBench(ctx);
  ctx.provide('sessions',{...sessions.sessions,refresh:async()=>{}});
  // The remote-access client is not ported: an allowing source for the session scope, and the root `remoteAccess`
  // keyed hook the import action reads (useRemoteAccess), as the original remote-access mount provides it.
  const allowed=createSnapshotStore(true);
  ctx.provide('remoteAccess',{source:()=>allowed});
  slots.provideRoot({keyedHooks:{remoteAccess:()=>allowed}});
  install(ctx,{name:'@deepseek-ai/dsh-client-ui-session',inject:sessionScope.inject,apply:sessionScope.apply});
  slots.register({name:'root',children:{'sidebar.session.action':{kind:'hoc',scope:'root'}}},RootProbe);
  install(ctx,pickerPlugin);
  install(ctx,chatImport);
  if(withFlow) install(ctx,{name:'probe-directory-flow',inject:['slots'],apply(plugin){
    plugin.slots.inject('workspace.picker.directoryFlow',()=>plugin.slots.register({name:'workspace.picker.directoryFlow'},ProbeFlow));
  }});
  const host=slots.hostFace();
  for(let i=0;i<20&&(host.factoryOf('workspace.picker')===undefined||slots.entries('sidebar.session.action').length===0);i++) await tick(1);
  const target=document.body.appendChild(document.createElement('div'));
  const shell=mountComponent(RootOutlet,target,{registry:host,owner:{}});
  await tick();
  return {ctx,host,list,creates,target,dispose:async()=>{await shell.destroy();await ctx.fiber.dispose?.();}};
}
const buttons=()=>[...document.querySelectorAll('button')];
const byLabel=label=>buttons().find(b=>b.getAttribute('aria-label')===label||b.textContent.trim()===label);
const workspaceButton=()=>document.querySelector('[role="dialog"] button[aria-haspopup="menu"]');
const menuItems=()=>[...document.querySelectorAll('[role="menuitem"]')].map(n=>n.textContent);
const click=async node=>{flushSync(()=>node.click());await tick();};

it('installs the original workspace.picker definition and the root workspaces hook from plugin.js',async()=>{
  const b=await bench();
  try {
    expect(pickerPlugin.name).toBe('@deepseek-ai/dsh-client-ui-workspace');
    expect(pickerPlugin.inject).toEqual(['slots','workspaces','locale']);
    expect(b.host.factoryOf('workspace.picker')).toMatchObject({name:'workspace.picker',scope:'root',locale:'workspace',
      children:{'workspace.picker.directoryFlow':{kind:'single',scope:'root'}},module:pickerPlugin.name,component:WorkspacePickerFactory});
    expect(b.host.root.getSnapshot().hooks.workspaces).toBe(b.ctx.workspaces.list);
  } finally {await b.dispose();}
});

it('chat-import renders the real WorkspacePickerFactory and an existing pick reaches its workspace field',async()=>{
  const b=await bench();
  try {
    await click(byLabel(importEn['action.label']));
    expect(document.querySelector('[role="dialog"]')).toBeTruthy();
    expect(workspaceButton().textContent).toBe(importEn['dialog.chooseWorkspace']);
    const anchor=document.querySelector('[data-slot-factory="workspace.picker"]');
    expect(anchor.getAttribute('data-plugin')).toBe(pickerPlugin.name);
    expect(document.querySelector('[role="menu"]')).toBeNull();
    await click(workspaceButton());
    expect(workspaceButton().getAttribute('aria-expanded')).toBe('true');
    expect(menuItems()).toEqual(['Alpha',ADD]);
    await click([...document.querySelectorAll('[role="menuitem"]')].find(n=>n.textContent==='Alpha'));
    // onPick reached ImportDialog: it records the Workspace and closes the picker.
    expect(document.querySelector('[role="menu"]')).toBeNull();
    expect(workspaceButton().getAttribute('aria-expanded')).toBe('false');
    expect(workspaceButton().textContent).toBe('Alpha');
    expect(workspaceButton().title).toBe('/projects/alpha');
    expect(b.creates).toEqual([]);
    // Reopened, the chosen row is the selected one (ImportDialog passes selectedId back).
    await click(workspaceButton());
    expect([...document.querySelectorAll('[role="menuitem"]')].find(n=>n.textContent==='Alpha').className).toMatch(/selected/);
  } finally {await b.dispose();}
});

it('creates the Workspace through the directory-flow occupant before chat-import hears the pick',async()=>{
  const b=await bench();
  try {
    await click(byLabel(importEn['action.label']));
    await click(workspaceButton());
    await click([...document.querySelectorAll('[role="menuitem"]')].find(n=>n.textContent===ADD));
    // Raising the flow closes the menu (ImportDialog's onClose); the occupant's pick starts the adoption.
    expect(document.querySelector('[role="menu"]')).toBeNull();
    await click(byLabel('probe pick'));
    expect(b.creates.map(c=>c.input)).toEqual([{path:'/tmp/project'}]);
    expect(byLabel('probe pick').disabled).toBe(true);
    expect(workspaceButton().textContent).toBe(importEn['dialog.chooseWorkspace']);
    const created=view('w-project','project','/tmp/project');
    b.list.set({...b.list.getSnapshot(),items:[...b.list.getSnapshot().items,created]});
    b.creates[0].resolve({ok:true,value:{workspace:created}});
    await tick();
    expect(byLabel('probe pick')).toBeUndefined();
    expect(workspaceButton().textContent).toBe('project');
    expect(workspaceButton().title).toBe('/tmp/project');
  } finally {await b.dispose();}
});

it('offers no Add workspace entry while nothing occupies the Factory hole (the product today)',async()=>{
  const b=await bench({withFlow:false});
  try {
    await click(byLabel(importEn['action.label']));
    await click(workspaceButton());
    expect(menuItems()).toEqual(['Alpha']);
  } finally {await b.dispose();}
});
