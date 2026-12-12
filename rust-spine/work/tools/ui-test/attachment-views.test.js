import React,{act} from 'react';
import {createRoot} from 'react-dom/client';
import {flushSync,tick} from 'svelte';
import {expect,it,vi} from 'vitest';
import {mountComponent} from './mount.svelte.js';
import {ImageGallery as OriginalGallery} from '../../upstream/adapters/packages/client/ui-attachment/src/MessageImage.tsx';
import Gallery from '../../app/src/attachments/ImageGallery.svelte';
import {AttachmentRail as OriginalRail} from '../../upstream/adapters/packages/client/ui-attachment/src/AttachmentRail.tsx';
import Rail from '../../app/src/attachments/AttachmentRail.svelte';
import {createRawSnippet} from 'svelte';
import Composer from '../../app/src/attachments/ComposerAttachments.svelte';
import {DropOverlay as OriginalDrop} from '../../upstream/adapters/packages/client/ui-attachment/src/DropOverlay.tsx';
import DropOverlay from '../../app/src/attachments/DropOverlay.svelte';
import Portal from '../../app/src/primitives/DocumentPortal.svelte';
import {outputBlocks} from '../../app/src/attachments/output-blocks.js';
import {messageImageLabels} from '../../app/src/attachments/labels.js';
import {createContextMenuBindings as originalMenuBindings} from '../../upstream/adapters/packages/client/ui-context-menu/src/client/trigger.ts';
import {createContextMenuBindings} from '../../app/src/client-modules/packages/client/ui-context-menu/src/client/trigger.js';

const labels=messageImageLabels((key,params)=>key+(params?.label??''));
const img={attachmentId:'sha256:'+'a'.repeat(64),bytes:18,mediaType:'image/png',name:'final.png',width:800,height:100};
async function mounted(original,ported,react,host,props) {
  if(!react) return mountComponent(ported,host,props);
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  const root=createRoot(host);
  let current={...props};
  const update=patch=>act(()=>{current={...current,...patch};root.render(React.createElement(original,current));});
  await update({});
  return {update,destroy:()=>act(()=>root.unmount())};
}
async function dispatch(react,fn) {
  if(react) await act(async()=>{await fn();});
  else {await fn();flushSync();await tick();}
}

for(const react of [true,false]) {
  const platform=react?'source':'Svelte';
  it.runIf(process.platform==='win32')(platform+' preserves gallery keys, geometry, image menu and drag-click suppression',async()=>{
    const host=document.body.appendChild(document.createElement('div'));
    const report=vi.fn(),start=vi.fn(()=>true),release=vi.fn(),openMenu=vi.fn();
    const fileDrag={prepare:vi.fn(async()=>({start,release})),reportFailure:report};
    const getTriggerProps=(react?originalMenuBindings:createContextMenuBindings)(openMenu,()=>true).getTriggerProps;
    const load=vi.fn(async()=>'blob:stored');load.peek=()=> 'blob:stored';
    const one={attachment:img};
    const view=await mounted(OriginalGallery,Gallery,react,host,{images:[one],load,align:'end',fileDrag,getTriggerProps,labels});
    try {
      const first=host.querySelector('button');
      expect(first.dataset.variant).toBe('single');
      expect([first.style.width,first.style.height]).toEqual(['240px','60px']);
      const node=first.querySelector('img');
      expect(node.style.objectPosition).toBe('left center');
      await view.update({images:[one,{preview:{url:'blob:echo',name:'echo.png'}},one]});
      expect(host.querySelector('button')).toBe(first);
      expect([...host.querySelectorAll('button')].map(button=>button.dataset.variant)).toEqual(['tile','tile','tile']);
      await dispatch(react,()=>first.dispatchEvent(new KeyboardEvent('keydown',{key:'F10',shiftKey:true,bubbles:true,cancelable:true})));
      expect(openMenu.mock.calls[0][0]).toEqual({kind:'image',value:{url:'blob:stored',name:'final.png',mediaType:'image/png'}});
      await dispatch(react,()=>node.dispatchEvent(new MouseEvent('pointerdown',{button:0,bubbles:true})));
      await dispatch(react,()=>node.dispatchEvent(new Event('dragstart',{bubbles:true,cancelable:true})));
      expect(start).toHaveBeenCalledOnce();
      await dispatch(react,()=>node.dispatchEvent(new Event('dragend',{bubbles:true})));
      await dispatch(react,()=>node.dispatchEvent(new MouseEvent('click',{detail:1,bubbles:true,cancelable:true})));
      expect(document.querySelector('[role=dialog]')).toBeNull();
      first.focus();
      await dispatch(react,()=>first.click());
      expect(document.querySelector('[role=dialog] img')?.getAttribute('src')).toBe('blob:stored');
      await dispatch(react,()=>window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true})));
      expect(document.activeElement).toBe(first);
      expect(release).toHaveBeenCalledOnce();
      expect(report).not.toHaveBeenCalled();
    } finally {await view.destroy();host.remove();}
  });

  it.runIf(process.platform==='win32')(platform+' cancels late attachment loads and retries only the failed attachment',async()=>{
    const host=document.body.appendChild(document.createElement('div'));
    let complete;
    const load=vi.fn(()=>new Promise(resolve=>{complete=resolve;}));
    const view=await mounted(OriginalGallery,Gallery,react,host,{
      images:[{attachment:img}],thumbnail:true,load,align:'start',labels,fileDrag:{},getTriggerProps:()=>({}),
    });
    try {
      expect(host.querySelector('button')?.getAttribute('aria-busy')).toBe('true');
      const fail=vi.fn().mockRejectedValueOnce(Error('file unavailable')).mockResolvedValue('blob:recovered');
      await dispatch(react,()=>view.update({load:fail}));
      await dispatch(react,()=>complete('blob:obsolete'));
      expect(host.querySelector('img')).toBeNull();
      expect(host.querySelector('button')?.getAttribute('title')).toBe(labels.loadFailed);
      await dispatch(react,()=>host.querySelector('button').click());
      expect(host.querySelector('img')?.getAttribute('src')).toBe('blob:recovered');
      expect(fail).toHaveBeenCalledTimes(2);
    } finally {await view.destroy();host.remove();}
  });

  it.runIf(process.platform==='win32')(platform+' reveals a newly added rail item and converts vertical wheel deltas',async()=>{
    const host=document.body.appendChild(document.createElement('div'));
    const renderItem=react?(item=>React.createElement('span',null,item.id)):createRawSnippet(item=>({render:()=>'<span>'+item().id+'</span>'}));
    const view=await mounted(OriginalRail,Rail,react,host,{items:[{id:'a'}],labels:{group:'rail',scrollLeft:'left',scrollRight:'right'},renderItem});
    try {
      const rail=host.querySelector('[role=group]');
      Object.defineProperties(rail,{scrollWidth:{value:500},clientWidth:{value:200}});
      rail.scrollBy=vi.fn();
      expect(rail.scrollLeft).toBe(0);
      await dispatch(react,()=>view.update({items:[{id:'a'},{id:'b'}]}));
      expect(rail.scrollLeft).toBe(300);
      const wheel=new WheelEvent('wheel',{deltaY:9,deltaMode:1,bubbles:true,cancelable:true});
      rail.dispatchEvent(wheel);
      expect(wheel.defaultPrevented).toBe(true);
      expect(rail.scrollBy).toHaveBeenCalledWith({left:60,behavior:'auto'});
    } finally {await view.destroy();host.remove();}
  });
}

it.runIf(process.platform==='win32')('keeps adjacent assistant images in one authorized gallery at their source index',()=>{
  const image={type:'image',attachment:img},text={type:'text',text:'a'},tool={type:'tool-call'};
  const loadImage=vi.fn();
  const positions=outputBlocks([text,image,image,tool,image],loadImage);
  expect(positions.map(row=>row.key)).toEqual([0,1,3,4]);
  expect(positions[1].images).toEqual({images:[{attachment:img},{attachment:img}],align:'start',loadImage});
  expect(positions[2].block).toBe(tool);
  expect(positions[3].images.images).toHaveLength(1);
});

it.runIf(process.platform==='win32')('composer exposes retry and removal and dismisses previews when their image leaves the draft',async()=>{
  const host=document.body.appendChild(document.createElement('div'));
  const attachment={kind:'image',id:'a',file:new File(['x'],'a.png',{type:'image/png'}),previewUrl:'blob:a'};
  const retry=vi.fn(),remove=vi.fn();
  const view=mountComponent(Composer,host,{attachments:[attachment],canAcceptDrop:true,onAddFiles:vi.fn(),
    onRemoveAttachment:remove,uploads:{a:{status:'error'}},onRetryFile:retry,uploadFailureText:()=>undefined,
    t:key=>key,readFileDrag:()=>undefined,useDocumentPortal:()=>Portal});
  try {
    host.querySelector('[aria-label="file.retry"]').click();expect(retry).toHaveBeenCalledWith('a');
    host.querySelector('[aria-label="image.remove"]').click();expect(remove).toHaveBeenCalledWith('a');
    view.update({uploads:{}});
    flushSync(()=>host.querySelector('[title="image.openOriginal"]').click());
    expect(document.querySelector('[role=dialog]')).toBeTruthy();
    view.update({attachments:[]});
    expect(document.querySelector('[role=dialog]')).toBeNull();
  } finally {await view.destroy();host.remove();}
});


it.runIf(process.platform==='win32')('keeps image overrides local to the selected domain and restores the official entry',async()=>{
  const {installProductServices}=await import('../../app/src/product-services.js');
  const service=installProductServices(undefined,{connect:()=>()=>{}});
  await service.ready();
  const {ctx}=service;
  const positions=['conversation.chat.user.images','conversation.chat.message.images','conversation.trajectory.images','tool.call.images'];
  const children=Object.fromEntries(positions.map(name=>[name,{kind:'single',scope:'session'}]));
  const release=ctx.slots.register({name:'root',children},Gallery);
  try {
    const drag=await import('../../app/src/attachments/file-drag.js');
    const plugin=await import('../../app/src/attachments/plugin.js');
    ctx.plugin({name:'test-file-drag',inject:drag.inject,apply:drag.apply});
    ctx.plugin({name:'test-image-positions',inject:plugin.inject,apply:plugin.apply});
    const host=ctx.slots.hostFace();
    await vi.waitFor(()=>expect(positions.every(name=>host.entriesOfSlot(name)[0]?.options.priority===100)).toBe(true));
    expect(host.factoryOf('conversation.images.content').scope).toBe('root');
    const defaults=new Map(positions.map(name=>[name,host.entriesOfSlot(name)[0]]));
    for(const name of positions) {
      const undo=ctx.slots.register({name,priority:0},Rail);
      try {
        expect(host.entriesOfSlot(name)[0]?.component).toBe(Rail);
        for(const other of positions.filter(key=>key!==name)) expect(host.entriesOfSlot(other)[0]).toBe(defaults.get(other));
      } finally {undo();}
      expect(host.entriesOfSlot(name)[0]).toBe(defaults.get(name));
    }
  } finally {release();await service.dispose();}
});


it.runIf(process.platform==='win32')('the mounted drop overlay keeps source artwork, accessible status and replacement behavior',async()=>{
  const sourceHost=document.body.appendChild(document.createElement('main')),portHost=document.body.appendChild(document.createElement('main'));
  const labels={title:'Add attachment',desc:'Supported files'};
  const source=await mounted(OriginalDrop,DropOverlay,true,sourceHost,{disabled:false,labels,Portal:React.Fragment});
  const port=await mounted(OriginalDrop,DropOverlay,false,portHost,{disabled:false,labels,Portal});
  function shape(el){
    return [el.namespaceURI,el.localName,[...el.attributes].map(a=>[a.name,a.value]).sort(),
      [...el.childNodes].filter(n=>n.nodeType===1||n.nodeType===3&&n.data).map(n=>n.nodeType===1?shape(n):n.data)];
  }
  let previous;
  try{
    for(const disabled of [false,false,true,false]){
      await source.update({disabled});port.update({disabled});await tick();
      const statuses=[sourceHost.querySelector('[role=status]'),document.querySelector('[data-document-portal] [role=status]')];
      expect(statuses.every(Boolean)).toBe(true);expect(shape(statuses[1])).toEqual(shape(statuses[0]));
      const svg=statuses.map(status=>status.querySelector('svg'));
      if(previous)for(const [i,node] of svg.entries())expect(node===previous.svg[i]).toBe(disabled===previous.disabled);
      previous={disabled,svg};
    }
  }finally{await port.destroy();await source.destroy();sourceHost.remove();portHost.remove();}
});
