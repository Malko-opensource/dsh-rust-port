import {expect,it,vi} from 'vitest';
import {clearMocks,mockIPC} from '@tauri-apps/api/mocks';
import {startDesktopModules} from '../../app/src/desktop-modules.js';
import {packageIds} from '../../app/src/packaged-module-catalog.js';
import {installDesktopServices} from '../../app/src/desktop-services.js';
import {registerDesktopWorkspace} from '../../app/src/main.js';
import {mountClient} from '../../app/src/client-modules/packages/client/web/src/mount.js';
import {defaultRules,enabledPaths} from '../../app/src/ported/packages/client/ui-sidebar-files/src/client/search-rules.ts';
import {SEARCH_PREFERENCES_KEY} from '../../app/src/client-modules/packages/client/ui-sidebar-files/src/client/search-preferences.js';
import packaged from '../../runtime/resources/packaged-modules.json';

const windows=it.runIf(process.platform==='win32');
const workspace='w1',session='s1',directory='C:/work',child=directory+'/src',path=child+'/guide.txt';

function boot() {
  const keys=['moduleSystem','renderer','shortcuts','resources','typertRegistry','connection','gateway',
    'remotes','workspaceFiles','settings','contextMenu','fileDrag','documentPreview','sidebarFiles','sidebarBrowser'];
  const rows=keys.map(key=>packaged.find(row=>row.id===packageIds[key]));
  expect(rows.every(Boolean)).toBe(true);
  return {rev:'desktop-files',entries:rows.map(row=>({id:row.id,url:'entry/'+row.id,rev:row.rev,immediately:row.immediately})),
    batches:rows.map(({id,rev})=>({phase:id===packageIds.moduleSystem?'bootstrap':'application',url:'batch/'+id,entries:[id],rev}))};
}

class EventSocket extends EventTarget {
  readyState=0;
  constructor() {
    super();
    queueMicrotask(()=>{if(this.readyState===0){this.readyState=1;this.dispatchEvent(new Event('open'));}});
  }
  send(text) {
    const frame=JSON.parse(text);
    if(frame.type==='open' && frame.endpoint==='$events'){
      const data=JSON.stringify({type:'item',streamId:frame.streamId,value:{type:'ready',clientId:'files',host:{home:directory}}});
      this.dispatchEvent(new MessageEvent('message',{data}));
    }
  }
  close(){if(this.readyState===3)return;this.readyState=3;this.dispatchEvent(new Event('close'));}
}

function packet(value) {
  const metadata=new TextEncoder().encode(JSON.stringify(value));
  const bytes=new Uint8Array(4+metadata.length);
  new DataView(bytes.buffer).setUint32(0,metadata.length,true);
  bytes.set(metadata,4);
  return bytes.buffer;
}

function carrier() {
  const opening=Promise.withResolvers(),pending=new Map(),calls=[],closed=[],watches=[];
  const stat={absolutePath:path,bytes:7,version:'v1'};
  const workspaceRow={workspaceId:workspace,title:'Work',path:directory};
  const row={sessionId:session,cwd:'C:/original',blank:false,updatedAt:1,projections:{kind:'cached',values:{title:'Files session'}}};
  let sequence=0,scopeClosed=false;
  mockIPC(async (command,args)=>{
    if(command==='follow_workspaces')return JSON.stringify({type:'baseline',value:{items:[workspaceRow],archivedSessionIds:[],pinnedSessionIds:[]}});
    if(command==='unfollow_workspaces')return;
    if(command==='list_workspace_sessions')return JSON.stringify({items:[row],pinnedSessionIds:[],archivedSessionIds:[],
      workspaces:[{workspaceId:workspace,sessionIds:[session]}],orderSummaries:[{id:session,updatedAt:1,blank:false}]});
    if(command==='open_session_history')return opening.promise;
    if(command==='close_session_history'){scopeClosed=true;return;}
    if(command==='session_turn_outline')return '[]';
    if(command==='session_history_page')return JSON.stringify({records:[],cursor:0,hasMore:false,projections:{asOfSeq:1,values:{workingDirectory:directory,title:'Files session'}}});
    if(command==='native_document_begin'){
      expect(scopeClosed).toBe(false);
      expect(args.lease).toBe(82);
      const id=String(++sequence);
      pending.set(id,{endpoint:args.endpoint});
      return id;
    }
    const active=pending.get(args.requestId);
    if(!active)throw Error('Unexpected desktop operation '+command);
    if(command==='native_document_end'){
      pending.delete(args.requestId);
      active.waiting?.reject(JSON.stringify({code:'gateway/cancelled',message:'closed',details:{}}));
      closed.push(active);
      return;
    }
    const wire=JSON.parse(args.args);
    expect(wire.workspaceFileScopeId).toBe(session);
    if(command==='native_document_watch_next'){
      if(!active.path){active.path=wire.path;watches.push(wire.path);return JSON.stringify({kind:'ready'});}
      active.waiting=Promise.withResolvers();
      return active.waiting.promise;
    }
    if(command!=='native_document_call')throw Error(command);
    calls.push([active.endpoint,wire]);
    if(active.endpoint==='workspaceFiles/list'){
      const entries=wire.path===directory?[{name:'.env',type:'file'},{name:'src',type:'directory'}]:[{name:'guide.txt',type:'file',size:7}];
      return packet({path:wire.path===directory?'':'src',entries,truncated:false});
    }
    if(active.endpoint==='workspaceFiles/search'){
      if(wire.request.query==='obsolete'){
        active.query=wire.request.query;
        active.waiting=Promise.withResolvers();
        return active.waiting.promise;
      }
      return packet({matches:[{path:'src/guide.txt',type:'file'}],truncated:false,incomplete:false});
    }
    if(active.endpoint==='workspaceFiles/stat')return packet(stat);
    if(active.endpoint==='workspaceFiles/read')return packet({...stat,offset:1,text:'content',lines:1,eof:true});
    throw Error(active.endpoint);
  });
  return {opening,calls,closed,watches,pending};
}

windows('opens Files from the guide, watches only drawn directories, searches with workspace preferences and opens the result in the reading tab',async()=>{
  const host=carrier(),target=document.createElement('main');
  const before=localStorage.getItem(SEARCH_PREFERENCES_KEY);
  localStorage.removeItem(SEARCH_PREFERENCES_KEY);
  document.body.append(target);
  vi.stubGlobal('ResizeObserver',class {observe(){}unobserve(){}disconnect(){}});
  vi.stubGlobal('matchMedia',media=>({media,matches:false,addEventListener(){},removeEventListener(){}}));
  vi.stubGlobal('WebSocket',EventSocket);
  vi.stubGlobal('fetch',async()=>new Response(JSON.stringify({code:'gateway/service-unavailable',message:'Unavailable',details:{}}),{status:503}));
  const textButton=label=>[...target.querySelectorAll('button')].find(el=>el.textContent.trim()===label);
  const tree=()=>target.querySelector('[data-files-page] [data-files-body]');
  const item=key=>[...(tree()?.querySelectorAll('[data-files-entry]')??[])].find(el=>el.dataset.filesPath===key);
  let loaded,services;
  try{
    loaded=await startDesktopModules({},async()=>boot());
    services=installDesktopServices(undefined,{connect:()=>()=>{}},undefined,loaded,{
      registerWorkspace:(ctx,sidebar)=>registerDesktopWorkspace(ctx,sidebar,loaded.modules.manifest)});
    await services.ready();
    await mountClient(services.ctx,target);
    await vi.waitFor(()=>expect(textButton('Work')).toBeDefined());
    textButton('Work').click();
    await vi.waitFor(()=>expect(textButton('Files session')).toBeDefined());
    textButton('Files session').click();
    const surface=()=>target.querySelector('[data-sidebar-right-session="s1"]');
    await vi.waitFor(()=>expect(surface()).toBeTruthy());
    if(!surface().hasAttribute('data-sidebar-right-open'))surface().querySelector('button').click();
    const guide=()=>surface().querySelector('[data-sidebar-right-guide-entry="files"]');
    await vi.waitFor(()=>expect(guide()).toBeTruthy());
    guide().click();
    await vi.waitFor(()=>expect(target.querySelector('[data-files-state="no-workspace"]')).toBeTruthy());
    expect(host.calls).toEqual([]);
    host.opening.resolve(82);
    await vi.waitFor(()=>expect(item(child)).toBeDefined());
    expect(host.calls).toContainEqual(['workspaceFiles/list',{workspaceFileScopeId:session,path:directory}]);
    expect(item(directory+'/.env')).toBeUndefined();
    item(child).querySelector('button').click();
    await vi.waitFor(()=>expect(item(path)).toBeDefined());
    expect(host.watches).toEqual(expect.arrayContaining([directory,child]));
    item(child).querySelector('button').click();
    await vi.waitFor(()=>expect(host.closed.some(record=>record.path===child)).toBe(true));
    expect(item(path)).toBeUndefined();
    target.querySelector('[data-files-search-toggle]').click();
    const input=()=>target.querySelector('[data-files-page] [data-files-search]');
    await vi.waitFor(()=>expect(input()).toBeTruthy());
    input().value='obsolete';
    input().dispatchEvent(new Event('input',{bubbles:true}));
    await vi.waitFor(()=>expect(host.calls.some(([name,wire])=>name==='workspaceFiles/search' && wire.request.query==='obsolete')).toBe(true));
    input().value='  guide  ';
    input().dispatchEvent(new Event('input',{bubbles:true}));
    const lastRequest=()=>host.calls.filter(([name])=>name==='workspaceFiles/search').at(-1)?.[1];
    await vi.waitFor(()=>expect(lastRequest()).toEqual({workspaceFileScopeId:session,
      request:{query:'guide',excludedPaths:enabledPaths(defaultRules()),includeHidden:false,respectGitignore:true}}));
    await vi.waitFor(()=>expect(host.closed.some(record=>record.query==='obsolete')).toBe(true));
    await vi.waitFor(()=>expect(item(path)?.querySelector('mark')?.textContent).toBe('guide'));
    target.querySelector('[data-files-show-hidden]').click();
    await vi.waitFor(()=>expect(lastRequest().request.includeHidden).toBe(true));
    target.querySelector('[data-files-search-settings-toggle]').click();
    const rules=()=>target.querySelector('[data-files-search-settings]');
    await vi.waitFor(()=>expect(rules()).toBeTruthy());
    rules().querySelector('[data-files-respect-gitignore]').click();
    await vi.waitFor(()=>expect(lastRequest().request.respectGitignore).toBe(false));
    rules().dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true}));
    await vi.waitFor(()=>expect(rules()).toBeNull());
    item(path).querySelector('button').click();
    await vi.waitFor(()=>expect(target.querySelector('[data-textpreview-plain]')?.textContent.trim()).toBe('content'));
    expect(host.calls).toContainEqual(['workspaceFiles/read',{workspaceFileScopeId:session,path,range:{offset:1}}]);
    expect(target.querySelector('[data-files-navigator-toggle]')).toBeTruthy();
    expect(target.querySelector('[data-slot-error],[data-factory-error]')).toBeNull();
  }finally{
    host.opening.resolve(82);
    await services?.dispose();
    await loaded?.dispose();
    clearMocks();
    vi.unstubAllGlobals();
    target.remove();
    if(before===null)localStorage.removeItem(SEARCH_PREFERENCES_KEY);else localStorage.setItem(SEARCH_PREFERENCES_KEY,before);
  }
  expect(host.pending.size).toBe(0);
});
