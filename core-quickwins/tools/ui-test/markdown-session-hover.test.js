import {flushSync,tick} from 'svelte';
import {expect,it,vi} from 'vitest';
import {mockIPC,clearMocks} from '@tauri-apps/api/mocks';
import Transcript from '../../app/src/SessionTranscript.svelte';
import Markdown from '../../app/src/markdown/Markdown.svelte';
import {markdownDelegate} from '../../app/src/markdown/delegate.js';
import {attachSessionImageHover,createSessionImageHover,sessionHoverSource} from '../../app/src/markdown/session-image-hover.js';
import {desktopDocumentRpc} from '../../app/src/native-document-rpc.js';
import {markdownLabels} from '../../upstream/adapters/packages/client/ui-primitives/tests/labels.client.ts';
import {mountComponent} from './mount.svelte.js';

const windows=it.runIf(process.platform==='win32');
const root='C:/workspace';
const name=root+'/images/chart.png';
const words={open:'Open image',loading:'Reading image',failed:'Image unavailable',close:'Close',dialog:'Image'};
const success=value=>({ok:true,value});
const bytes=Uint8Array.of(1,2,3);
const metadata={absolutePath:name,bytes:bytes.length,version:'file-version'};

function delegate(read,stat=async()=>success(metadata),ownsLease=()=>true){
  return attachSessionImageHover({labels:words,resolve:()=>undefined},createSessionImageHover({
    directory:root,sessionId:'session',ownsLease,workspaceFiles:()=>({readBytes:read,stat}),
  }));
}
function packet(meta,data=new Uint8Array()){
  const header=new TextEncoder().encode(JSON.stringify(meta)),out=new Uint8Array(4+header.length+data.length);
  new DataView(out.buffer).setUint32(0,header.length,true);
  out.set(header,4);out.set(data,4+header.length);
  return out;
}
function open(src,path='images/chart.png'){
  const target=document.body.appendChild(document.createElement('div'));
  const ctx=new Map([[markdownDelegate,()=>({fileImages:src,openFile:()=>{}})]]);
  const view=mountComponent(Markdown,target,{text:'[Chart]('+path+')',streaming:false,labels:markdownLabels},ctx);
  const button=()=>target.querySelector('button');
  function pointer(type){
    const evt=new Event(type);
    Object.defineProperty(evt,'pointerType',{value:'pen'});
    button().parentElement.dispatchEvent(evt);
  }
  return {view,target,button,pointer,async dispose(){await view.destroy();target.remove();}};
}
function objectUrls() {
  const create=vi.fn(()=> 'blob:fixture/image'),revoke=vi.fn();
  const before=[Object.getOwnPropertyDescriptor(URL,'createObjectURL'),Object.getOwnPropertyDescriptor(URL,'revokeObjectURL')];
  for(const [key,fn] of [['createObjectURL',create],['revokeObjectURL',revoke]])
    Object.defineProperty(URL,key,{configurable:true,writable:true,value:fn});
  return {create,revoke,restore(){['createObjectURL','revokeObjectURL'].forEach((key,i)=>{
    if(before[i]) Object.defineProperty(URL,key,before[i]); else delete URL[key];
  });}};
}
async function dwell(ui) {
  ui.pointer('pointerenter');await vi.advanceTimersByTimeAsync(500);await tick();
}

windows('a settled Markdown hover reads the permitted file with the native document lease only after dwell, and retires its image on close',async()=>{
  vi.useFakeTimers();
  const calls=[],pending=new Map(),urls=objectUrls();
  const rpc=desktopDocumentRpc(async(command,args)=>{
    calls.push([command,args]);
    if(command==='native_document_begin'){
      const id='request-'+pending.size;pending.set(id,args.endpoint);return id;
    }
    if(command==='native_document_end')return;
    if(command==='native_document_call')return pending.get(args.requestId)==='workspaceFiles/stat'
      ?packet(metadata):packet({...metadata,offset:0,eof:true},bytes);
    throw Error(command);
  },id=>id==='session'?73:undefined);
  const files=delegate((scope,path,options,signal)=>rpc.call('/api','workspaceFiles/readBytes',{args:{workspaceFileScopeId:scope,path,options}},signal),
    (scope,path,signal)=>rpc.call('/api','workspaceFiles/stat',{args:{workspaceFileScopeId:scope,path}},signal));
  let ui;
  try{
    ui=open(files);
    expect(calls).toEqual([]);
    ui.pointer('pointerenter');await vi.advanceTimersByTimeAsync(499);ui.pointer('pointerleave');await vi.advanceTimersByTimeAsync(500);
    expect(calls).toEqual([]);
    await dwell(ui);
    expect(calls.filter(([cmd])=>cmd==='native_document_begin').map(([,a])=>a)).toEqual([
      {endpoint:'workspaceFiles/stat',lease:73},{endpoint:'workspaceFiles/readBytes',lease:73},
    ]);
    expect(calls.filter(([cmd])=>cmd==='native_document_call').map(([,a])=>JSON.parse(a.args))).toEqual([
      {workspaceFileScopeId:'session',path:'./images/chart.png'},
      {workspaceFileScopeId:'session',path:name,options:{}},
    ]);
    const image=document.querySelector('img[alt="images/chart.png"]');
    expect(image?.getAttribute('src')).toBe('blob:fixture/image');
    expect(urls.create.mock.calls[0][0]).toMatchObject({type:'image/png',size:3});
    flushSync(()=>window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape'})));
    expect(image.isConnected).toBe(false);
    expect(urls.revoke.mock.calls).toEqual([['blob:fixture/image']]);
    expect(calls.filter(([cmd])=>cmd==='native_document_end')).toHaveLength(2);
  } finally{await ui?.dispose();urls.restore();vi.useRealTimers();}
});

windows('pending hover is aborted on unmount and a late read never mints an object URL',async()=>{
  vi.useFakeTimers();
  const urls=objectUrls(),pending=Promise.withResolvers();
  let signal,ui;
  try{
    ui=open(delegate(async(_scope,_path,_options,s)=>{signal=s;return pending.promise;}));
    await dwell(ui);
    expect(signal.aborted).toBe(false);
    expect(document.querySelector('[role=status]').textContent).toContain(words.loading);
    await ui.dispose();ui=undefined;
    expect(signal.aborted).toBe(true);
    pending.resolve(success({...metadata,offset:0,eof:true,data:bytes}));await tick();await vi.advanceTimersByTimeAsync(0);
    expect(urls.create).not.toHaveBeenCalled();
  } finally{await ui?.dispose();urls.restore();vi.useRealTimers();}
});

windows('absent leases, foreign paths, protocols, traversal, escaped parent links and incomplete data never yield preview bytes',async()=>{
  const read=vi.fn(async()=>success({...metadata,data:bytes,offset:0,eof:false}));
  const stat=vi.fn(async()=>success(metadata));
  let authorized=true;
  const owner=delegate(read,stat,()=>authorized);
  for(const path of ['https://example.invalid/private.png','file:///C:/secret/a.png','blob:local.png','C:/workspace2/a.png',
    'C:/workspace/../private/a.png','//server/share/a.png','\\\\?\\C:\\secret.png','../other.png','folder/x.png:stream','notes.md'])
    expect(sessionHoverSource(owner,path)).toBeUndefined();
  expect(stat).not.toHaveBeenCalled();
  const image=sessionHoverSource(owner,'c:/workspace/images/chart.png');
  authorized=false;
  expect(sessionHoverSource(owner,'images/chart.png')).toBeUndefined();
  await expect(image.read(image.path,image.type,new AbortController().signal)).rejects.toThrow();
  expect(stat).not.toHaveBeenCalled();
  authorized=true;
  stat.mockResolvedValueOnce(success({...metadata,absolutePath:'C:/other/chart.png'}));
  await expect(image.read(image.path,image.type,new AbortController().signal)).rejects.toThrow();
  expect(read).not.toHaveBeenCalled();
  await expect(image.read(image.path,image.type,new AbortController().signal)).rejects.toThrow();
  read.mockResolvedValueOnce(success({...metadata,absolutePath:'C:/other/chart.png',data:bytes,offset:0,eof:true}));
  await expect(image.read(image.path,image.type,new AbortController().signal)).rejects.toThrow();
  expect(sessionHoverSource({labels:words,resolve:()=>undefined},name)).toBeUndefined();
});

windows.each(['hover','inline'])('the desktop transcript binds a settled Markdown %s image to its own open session lease',async(mode)=>{
  if(mode==='inline') vi.stubGlobal('IntersectionObserver',undefined);
  const markdown=(mode==='inline'?'!':'')+'[Open diagram](images/chart.png)';
  const events=[],active=new Map(),urls=objectUrls();
  const at=(seq,type,data,extra)=>({type:'event',event:{seq,time:1000+seq,type,data,...extra}});
  const coords={turn:1,step:1};
  const records=[at(1,'turn/start',{turn:1}),at(2,'step/start',coords),
    at(3,'assistant/message',{...coords,stream:[],message:{role:'assistant',id:'msg',
      source:{kind:'model',provider:'fixture',model:'test'},content:[{type:'text',text:markdown}]}},{surfaceOp:'append'}),
    at(4,'step/end',coords),at(5,'turn/end',{turn:1,reason:{kind:'completed'}})];
  const rpc=desktopDocumentRpc();
  mockIPC((command,args)=>{
    events.push([command,args]);
    if(command==='open_session_history')return 127;
    if(command==='close_session_history')return;
    if(command==='session_turn_outline')return '[]';
    if(command==='session_output_next')return 'null';
    if(command==='session_history_page')return JSON.stringify({records,cursor:5,hasMore:false});
    if(command==='native_document_begin'){
      const id='doc'+active.size;active.set(id,args.endpoint);return id;
    }
    if(command==='native_document_call')
      return active.get(args.requestId)==='workspaceFiles/stat'?packet(metadata):packet({...metadata,offset:0,eof:true},bytes);
    if(command==='native_document_end')return;
    throw Error(command);
  });
  const workspaceFiles={
    stat:(id,path,signal)=>rpc.call('/api','workspaceFiles/stat',{args:{workspaceFileScopeId:id,path}},signal),
    readBytes:(id,path,options,signal)=>rpc.call('/api','workspaceFiles/readBytes',{args:{workspaceFileScopeId:id,path,options}},signal),
  };
  const services={remote:{workspaceFiles},sidebarRight:{openResource:vi.fn()}};
  const target=document.body.appendChild(document.createElement('div'));
  let view;
  try{
    view=mountComponent(Transcript,target,{workspaceId:'workspace',sessionId:'owned-session',directory:root,language:'en',title:'Session',
      base:{close:'Close',retry:'Retry'},commandContext:{get:key=>services[key]},onClose(){}});
    if(mode==='hover'){
      const button=()=>[...target.querySelectorAll('article button')].find(node=>node.textContent==='Open diagram');
      await expect.poll(button).toBeTruthy();
      expect(active.size).toBe(0);
      const enter=new Event('pointerenter');Object.defineProperty(enter,'pointerType',{value:'pen'});
      button().parentElement.dispatchEvent(enter);
    }
    const selector=mode==='hover'?'img[alt="images/chart.png"]':'article button img[alt="Open diagram"]';
    await expect.poll(()=>document.querySelector(selector)?.getAttribute('src'),{timeout:2500}).toBe('blob:fixture/image');
    expect(events.filter(([name])=>name==='native_document_begin').map(([,args])=>args)).toEqual([
      {endpoint:'workspaceFiles/stat',lease:127},{endpoint:'workspaceFiles/readBytes',lease:127},
    ]);
    expect(events.filter(([name])=>name==='native_document_call').map(([,args])=>JSON.parse(args.args).workspaceFileScopeId))
      .toEqual(['owned-session','owned-session']);
  } finally{
    await view?.destroy();target.remove();urls.restore();clearMocks();
    if(mode==='inline') vi.unstubAllGlobals();
  }
  expect(urls.revoke.mock.calls).toEqual([['blob:fixture/image']]);
});

function inline(fileImages,text,extra={},handlers={}) {
  const target=document.body.appendChild(document.createElement('div'));
  const context=new Map([[markdownDelegate,()=>({fileImages,...handlers})]]);
  const view=mountComponent(Markdown,target,{text,streaming:false,labels:markdownLabels,...extra},context);
  return {target,view,async dispose(){await view.destroy();target.remove();}};
}

windows('a local inline image reads on viewport entry after settlement and uses the original Markdown image controls',async()=>{
  const urls=objectUrls(),observations=[];
  class Observer {
    constructor(notify) {this.notify=notify;}
    observe(node) {this.node=node;observations.push(this);}
    disconnect() {}
  }
  vi.stubGlobal('IntersectionObserver',Observer);
  const read=vi.fn(async()=>success({...metadata,data:bytes,offset:0,eof:true}));
  const stat=vi.fn(async()=>success(metadata));
  const owner=delegate(read,stat);
  const prepare=vi.fn(async()=>({start:()=>true,release:vi.fn()}));
  owner.fileDrag={prepare,reportFailure:vi.fn()};
  owner.resourceAddress=path=>'session-file:'+path;
  const menu=vi.fn(()=>({}));
  let ui;
  try {
    ui=inline(owner,'![Photo](images/chart.png)',{streaming:true},{getTriggerProps:menu});
    expect(ui.target.textContent).toContain('Photo');
    expect(observations).toHaveLength(0);
    ui.view.update({streaming:false});
    expect(observations).toHaveLength(1);
    const io=observations[0];
    flushSync(()=>io.notify([{target:io.node,isIntersecting:false}]));
    expect(stat).not.toHaveBeenCalled();
    flushSync(()=>io.notify([{target:io.node,isIntersecting:true}]));
    await expect.poll(()=>ui.target.querySelector('button[aria-label="Open image: Photo"]')).toBeTruthy();
    const opener=ui.target.querySelector('button'),img=opener.querySelector('img');
    expect(stat.mock.calls[0].slice(0,2)).toEqual(['session','./images/chart.png']);
    expect(read.mock.calls[0].slice(0,3)).toEqual(['session',name,{}]);
    expect(img.getAttribute('src')).toBe('blob:fixture/image');
    expect(menu).toHaveBeenCalledWith({kind:'image',path:'images/chart.png',url:'blob:fixture/image'});
    flushSync(()=>img.dispatchEvent(new MouseEvent('pointerdown',{button:0,bubbles:true})));
    expect(prepare.mock.calls[0][0]).toMatchObject({kind:'blob',blob:urls.create.mock.calls[0][0],
      mediaType:'image/png',name:'chart.png',resourceAddress:'session-file:images/chart.png'});
    opener.focus();flushSync(()=>opener.click());await tick();
    const dialog=document.querySelector('[role=dialog][aria-label="Image"]');
    expect(dialog.querySelector('img').getAttribute('src')).toBe(img.getAttribute('src'));
    flushSync(()=>document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true})));
    await tick();expect(document.activeElement).toBe(opener);
    ui.view.update({text:'![Changed](images/chart.png)'});
    expect(ui.target.querySelector('img')).toBe(img);
    expect(read).toHaveBeenCalledTimes(1);
    flushSync(()=>img.dispatchEvent(new Event('error')));
    expect(ui.target.textContent).toContain('Image unavailable · Changed');
    expect(urls.revoke.mock.calls).toEqual([['blob:fixture/image']]);
  } finally { await ui?.dispose();urls.restore();vi.unstubAllGlobals(); }
  expect(urls.revoke).toHaveBeenCalledTimes(1);
});

windows('linked local inline images keep one activation and explicit path-image and web owners retain their routes',async()=>{
  vi.stubGlobal('IntersectionObserver',undefined);
  const urls=objectUrls(),openFile=vi.fn(),read=vi.fn(async()=>success({...metadata,data:bytes,offset:0,eof:true}));
  const stat=vi.fn(async()=>success(metadata)),owner=delegate(read,stat);
  let ui;
  try {
    ui=inline(owner,'[![Chart](images/chart.png)](images/chart.png)',{},{openFile});
    await expect.poll(()=>ui.target.querySelector('img')?.getAttribute('src')).toBe('blob:fixture/image');
    expect(ui.target.querySelectorAll('button')).toHaveLength(1);
    flushSync(()=>ui.target.querySelector('button').click());
    expect(openFile).toHaveBeenCalledWith('images/chart.png',undefined);
    expect(document.querySelector('[role=dialog]')).toBeNull();
    const text='![Chart](images/chart.png)';
    ui.view.update({text,pathImages:{resolve:()=>undefined}});
    expect(ui.target.querySelector('img')).toBeNull();
    ui.view.update({pathImages:{resolve:()=> 'blob:attachment/local'}});
    expect(ui.target.querySelector('img').getAttribute('src')).toBe('blob:attachment/local');
    ui.view.update({text:'![Web](https://example.invalid/image.png)',pathImages:undefined});
    expect(ui.target.querySelector('img').getAttribute('src')).toBe('https://example.invalid/image.png');
    expect(stat).toHaveBeenCalledTimes(1);
    expect(read).toHaveBeenCalledTimes(1);
    expect(urls.revoke.mock.calls).toEqual([['blob:fixture/image']]);
  } finally { await ui?.dispose();urls.restore();vi.unstubAllGlobals(); }
});

windows('retiring a native inline image aborts its unfinished read before a following image publishes',async()=>{
  vi.stubGlobal('IntersectionObserver',undefined);
  const urls=objectUrls(),first=Promise.withResolvers();
  const nextMeta={...metadata,absolutePath:root+'/next.png'};
  const stat=vi.fn(async(_id,path)=>success(path==='./next.png'?nextMeta:metadata));
  const read=vi.fn(async(_id,path)=>path===name?first.promise:success({...nextMeta,data:bytes,offset:0,eof:true}));
  let ui;
  try {
    ui=inline(delegate(read,stat),'![Old](images/chart.png)');
    await expect.poll(()=>read.mock.calls.length).toBe(1);
    const signal=read.mock.calls[0][3];
    ui.view.update({text:'![Next](next.png)'});
    expect(signal.aborted).toBe(true);
    await expect.poll(()=>ui.target.querySelector('img')?.alt).toBe('Next');
    first.resolve(success({...metadata,data:bytes,offset:0,eof:true}));
    await first.promise;await tick();
    expect(urls.create).toHaveBeenCalledTimes(1);
    expect(urls.revoke).not.toHaveBeenCalled();
  } finally { await ui?.dispose();urls.restore();vi.unstubAllGlobals(); }
  expect(urls.revoke.mock.calls).toEqual([['blob:fixture/image']]);
});
