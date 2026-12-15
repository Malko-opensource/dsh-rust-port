import {it, expect, vi} from 'vitest';
import {clearMocks, mockIPC} from '@tauri-apps/api/mocks';
import {registerDesktopWorkspace} from '../../app/src/main.js';
import {startDesktopModules} from '../../app/src/desktop-modules.js';
import {installDesktopServices} from '../../app/src/desktop-services.js';
import {packageIds} from '../../app/src/packaged-module-catalog.js';
import packaged from '../../runtime/resources/packaged-modules.json';
import {mountClient} from '../../app/src/client-modules/packages/client/web/src/mount.js';
import {menuEntries} from '../../app/src/context-menu/menu-entries.js';
import IconEllipsis from '../../app/src/ported/packages/client/ui-primitives/src/client/icons/components/IconEllipsisOutlineRegular.svelte';
import ContextMenuButton from '../../app/src/context-menu/ContextMenuButton.svelte';
import {mountComponent} from './mount.svelte.js';

const windows = it.runIf(process.platform === 'win32');

windows('preserves separators, keyboard bindings, recursive children and keyed icon ownership', () => {
  const shortcut = {id:'files.action', keys:['F2']};
  const icon = {key:'file-type', detail:5};
  const slot = vi.fn(() => ({slotKey:'contextMenu.icon'}));
  const items = [{id:'file', label:'File', icon, separatorBefore:true, commandId:'files.action',
    children:[{id:'rename', label:'Rename', disabled:'read only', danger:true}]}];
  expect(menuEntries(items,[shortcut],slot)).toEqual([
    {type:'separator',id:'file:separator'},
    {id:'file',label:'File',shortcut,icon:{slotKey:'contextMenu.icon'},
      submenu:[{id:'rename',label:'Rename',disabled:'read only',danger:true}]},
  ]);
  expect(slot).toHaveBeenCalledWith('contextMenu.icon',{icon},{entryKey:'file-type'});
});

windows.each(['sm','row'])('registers and toggles the %s button with its own opener and anchored point', async size => {
  const target = document.createElement('section');
  document.body.append(target);
  vi.stubGlobal('ResizeObserver',class {observe() {} disconnect() {}});
  const toggle = vi.fn(), file = {kind:'file',value:{sessionId:'s',path:'readme.txt'}};
  const button = mountComponent(ContextMenuButton,target,{target:file,label:'File actions',opener:'unique',size,toggle,
    useOpener:select=>select(null),useRegisteredKinds:select=>select([])});
  try {
    expect(target.querySelector('button')).toBeNull();
    button.update({useRegisteredKinds:select=>select(['file'])});
    const element = target.querySelector('button');
    expect(element.getAttribute('aria-expanded')).toBe('false');
    expect(element.getAttribute('aria-label')).toBe('File actions');
    vi.spyOn(element,'getBoundingClientRect').mockReturnValue({left:8,bottom:21});
    element.click();
    expect(document.activeElement).toBe(element);
    expect(toggle).toHaveBeenCalledWith('unique',file,{x:8,y:21});
    button.update({useOpener:select=>select('unique')});
    expect(element.getAttribute('aria-expanded')).toBe('true');
    button.update({useRegisteredKinds:select=>select([])});
    expect(target.querySelector('button')).toBeNull();
  } finally { await button.destroy(); target.remove(); vi.unstubAllGlobals(); }
});

function graph() {
  const ids = ['moduleSystem','renderer','resources','shortcuts','connection','typertRegistry','gateway','remotes',
    'workspaceFiles','settings','contextMenu','fileDrag','documentPreview'].map(key=>packageIds[key]);
  for (const id of ids) expect(packaged.find(entry=>entry.id===id)).toBeDefined();
  for (const id of [packageIds.contextMenu,packageIds.documentPreview])
    expect(packaged.find(entry=>entry.id===id).configPath).toBeTypeOf('string');
  return {rev:'desktop-document',entries:ids.map(id=>({id,url:'entry/'+id,rev:'one',immediately:id===packageIds.moduleSystem})),
    batches:ids.map(id=>({phase:id===packageIds.moduleSystem?'bootstrap':'application',url:'batch/'+id,entries:[id],rev:'one'}))};
}

windows('opens an observed Session Markdown link through the packaged root, reads the selected line and renders both overlays', async () => {
  const session = 's1', workspace = 'w1', directory = 'C:\\work\\moved', path = directory+'\\guide.txt';
  const historyCloses = [], calls = [], watches = [];
  const action = vi.fn(), seen = [];
  const stat = {absolutePath:path,version:'v1',bytes:12};
  const workspaceRow = {workspaceId:workspace,title:'My workspace',path:'C:\\work'};
  const summary = {sessionId:session,cwd:'C:\\work',blank:false,updatedAt:17,
    projections:{kind:'cached',values:{title:'File conversation'}}};
  const records = [{type:'event',event:{type:'assistant/message',seq:4,surfaceOp:'append',
    data:{message:{content:[{type:'text',text:'[Open guide](./guide.txt#L2)'}]}}}}];
  mockIPC((name,args)=>{
    if (name==='follow_workspaces') return JSON.stringify({type:'baseline',value:{items:[workspaceRow],archivedSessionIds:[],pinnedSessionIds:[]}});
    if (name==='unfollow_workspaces') return;
    if (name==='list_workspace_sessions') return JSON.stringify({items:[summary],archivedSessionIds:[],pinnedSessionIds:[],
      workspaces:[{workspaceId:workspace,sessionIds:[session]}],orderSummaries:[{id:session,updatedAt:17,blank:false}]});
    if (name==='open_session_history') return 10;
    if (name==='session_turn_outline') return '[]';
    if (name==='session_history_page') return JSON.stringify({records,cursor:4,hasMore:false,
      projections:{asOfSeq:4,values:{title:'File conversation',workingDirectory:directory}}});
    if (name==='close_session_history') { historyCloses.push(args.lease); return; }
    throw Error('Unexpected desktop IPC '+name);
  });
  const rpc = {
    async call(_base,endpoint,payload) {
      calls.push([endpoint,payload.args]);
      if (endpoint==='workspaceFiles/read') return {ok:true,value:{...stat,offset:1,lines:2,eof:true,text:'first\nsecond'}};
      if (endpoint==='workspaceFiles/stat') return {ok:true,value:stat};
      return {ok:false,error:{code:'gateway/service-unavailable',message:'Unavailable',details:{endpoint}}};
    },
    async *open(_base,endpoint,payload,signal) {
      if (endpoint==='$events') yield {type:'ready',clientId:'test',host:{home:'C:\\work'}};
      else if (endpoint==='workspaceFiles/changes') { watches.push(payload.args); yield {kind:'ready'}; }
      else throw Error('Unexpected stream '+endpoint);
      if (!signal.aborted) await new Promise(resolve=>signal.addEventListener('abort',resolve,{once:true}));
    },
  };
  vi.stubGlobal('__DSH_TRANSPORT__',{rpc});
  vi.stubGlobal('ResizeObserver',class {observe() {} unobserve() {} disconnect() {}});
  vi.stubGlobal('matchMedia',media=>({media,matches:false,addEventListener() {},removeEventListener() {}}));
  const container = document.createElement('main');
  document.body.append(container);
  const buttonByText = text => [...container.querySelectorAll('button')].find(button=>button.textContent.trim()===text);
  let loaded, services, unregister, releaseIcon;
  try {
    loaded = await startDesktopModules({},async()=>graph());
    services = installDesktopServices(undefined,{connect:()=>()=>{}},undefined,loaded,{
      registerWorkspace:(ctx,sidebar)=>registerDesktopWorkspace(ctx,sidebar,loaded.modules.manifest)});
    await services.ready();
    await mountClient(services.ctx, container);
    const {ctx} = services;
    const host = ctx.slots.hostFace();
    expect(host.entriesOfSlot('shell.overlay').map(entry=>entry.options.id)).toEqual(expect.arrayContaining(['context-menu','file-drag.feedback']));
    expect(host.entriesOfSlot('sidebar.right.pane.tab').map(entry=>entry.options.key)).toContain(packageIds.documentPreview);
    expect(host.entriesOfSlot('sidebar.right.pane.tab.title').map(entry=>entry.options.key)).toContain(packageIds.documentPreview);
    await vi.waitFor(()=>expect(buttonByText('My workspace')).toBeDefined());
    buttonByText('My workspace').click();
    await vi.waitFor(()=>expect(buttonByText('File conversation')).toBeDefined());
    buttonByText('File conversation').click();
    await vi.waitFor(()=>expect(buttonByText('Open guide')).toBeDefined());
    buttonByText('Open guide').click();
    const file = {workspaceFileScopeId:session,path:'C:/work/moved/guide.txt'};
    await vi.waitFor(()=>expect(container.querySelector('[data-textpreview-target="2"]')?.textContent.trim()).toBe('second'));
    expect(calls).toContainEqual(['workspaceFiles/read',{...file,range:{offset:1}}]);
    await vi.waitFor(()=>expect(calls).toContainEqual(['workspaceFiles/stat',file]));
    expect(watches).toContainEqual(file);
    releaseIcon = ctx.slots.register({name:'contextMenu.icon',key:'inspect'}, IconEllipsis);
    unregister = ctx.contextMenus.register({id:'inspect',target:'file',order:0,resolve(value) {
      seen.push(value);
      return [{id:'inspect',label:'Inspect file',icon:{key:'inspect'},run:action}];
    }});
    const label = container.querySelector('[data-textpreview-path]');
    label.dispatchEvent(new KeyboardEvent('keydown',{key:'ContextMenu',bubbles:true,cancelable:true}));
    const item = ()=>[...document.querySelectorAll('[role="menuitem"]')].find(node=>node.textContent.includes('Inspect file'));
    await vi.waitFor(()=>expect(item()).toBeDefined());
    expect(item().querySelector('[data-slot="contextMenu.icon"] svg')).toBeTruthy();
    expect(seen.at(-1)).toMatchObject({sessionId:session,path,line:2});
    item().click();
    expect(action).toHaveBeenCalledOnce();
    ctx.fileDrag.actions.reportFailure();
    await vi.waitFor(()=>expect([...document.querySelectorAll('[role="alert"]')].some(el=>el.textContent===ctx.locale.bind('fileDrag')('failed'))).toBe(true));
    expect(container.querySelector('[data-slot-error]')).toBeNull();
  } finally {
    unregister?.();
    releaseIcon?.();
    await services?.dispose();
    await loaded?.dispose();
    container.remove();
    clearMocks();
    vi.unstubAllGlobals();
  }
  expect(historyCloses).toEqual([10]);
});
