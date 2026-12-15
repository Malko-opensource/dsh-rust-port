import React,{act,createRef} from 'react';
import {createRoot} from 'react-dom/client';
import {createRawSnippet,flushSync,tick} from 'svelte';
import {expect,it,vi} from 'vitest';
import {mountComponent} from './mount.svelte.js';
import {ImageBody as ReferenceImage} from '../../upstream/adapters/packages/client/ui-sidebar-documentpreview/src/client/image/ImageBody.tsx';
import {ZoomViewport as ReferenceViewport} from '../../upstream/adapters/packages/client/ui-sidebar-documentpreview/src/client/zoom/ZoomViewport.tsx';
import {ZoomControls as ReferenceControls} from '../../upstream/adapters/packages/client/ui-primitives/src/client/ZoomControls.tsx';
import Image from '../../app/src/documents/ImageBody.svelte';
import Controls from '../../app/src/documents/ZoomControls.svelte';
import Viewport from '../../app/src/documents/ZoomViewport.svelte';
import Code from '../../app/src/documents/CodeBody.svelte';
import {PdfBody as ReferencePdf} from '../../upstream/adapters/packages/client/ui-sidebar-documentpreview/src/client/pdf/pdf.tsx';
import PdfBody from '../../app/src/documents/PdfBody.svelte';
import Office from '../../app/src/documents/OfficeBody.svelte';
import FontNotice from '../../app/src/documents/FontNotice.svelte';
import {OfficeBody as ReferenceOffice} from '../../upstream/adapters/packages/client/ui-sidebar-documentpreview/src/client/office/OfficeBody.tsx';
import {FontNotice as ReferenceNotice} from '../../upstream/adapters/packages/client/ui-sidebar-documentpreview/src/client/office/FontNotice.tsx';
import {createDocumentPortal as referencePortal} from '../../upstream/adapters/packages/client/ui-renderer/src/client/document-portal.tsx';
import {createDocumentPortal} from '../../app/src/renderer-host.js';
import {en} from '../../app/src/client-modules/packages/client/ui-sidebar-documentpreview/src/client/image/locales.js';

const windows=it.runIf(process.platform==='win32');
const pdf=vi.hoisted(()=>({open:vi.fn()}));
vi.mock('../../upstream/adapters/packages/client/ui-sidebar-documentpreview/src/client/pdf/runtime.ts',()=>({openPdf:pdf.open}));
vi.mock('../../app/src/client-modules/packages/client/ui-sidebar-documentpreview/src/client/pdf/runtime.js',()=>({openPdf:pdf.open}));
vi.mock('../../upstream/adapters/packages/client/ui-sidebar-documentpreview/src/client/pdf/text.ts',()=>({pdfTextRenderer:vi.fn()}));
vi.mock('../../app/src/client-modules/packages/client/ui-sidebar-documentpreview/src/client/pdf/text.js',()=>({pdfTextRenderer:vi.fn()}));
const labels={controls:'Zoom controls',menu:'Choose zoom',out:'Zoom out',into:'Zoom in',fitWidth:'Fit width',value:n=>n+'%'};
const translate=(key,params={})=>Object.entries(params).reduce((value,[name,arg])=>value.replace('{'+name+'}',String(arg)),en[key]??key);

async function attach(original,source,ported,host,props,withRef=false){
  if(!original){
    const view=mountComponent(ported,host,props);
    return {...view,handle:()=>view.instance};
  }
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  const root=createRoot(host),ref=createRef();
  let current=props;
  const update=patch=>act(()=>{current={...current,...patch};root.render(React.createElement(source,{...current,...(withRef?{ref}:{})}));});
  await update({});
  return {update,handle:()=>ref.current,destroy:()=>act(()=>root.unmount())};
}
async function change(original,operation){
  if(original)await act(async()=>{await operation();});
  else {await operation();flushSync();await tick();}
}
function button(host,label){return host.querySelector('button[aria-label="'+label+'"]');}

for(const original of [true,false]){
  const platform=original?'reference':'Svelte';
  windows(platform+' binds Office reads to a content revision and cancels superseded work',async()=>{
    const host=document.body.appendChild(document.createElement('div'));
    const tab={id:'office',signal:new AbortController().signal};
    const load=vi.fn(),retry=vi.fn(),request=revision=>({kind:'renderer',revision,reload:retry,loaded:vi.fn(),failed:vi.fn()});
    const first=request(1),replacement=request(2);
    const empty={byTab:{},nativeUnavailable:{}};
    const view=await attach(original,ReferenceOffice,Office,host,{
      resourceAddress:'dsh-resource://file/session/s/report.doc',content:first,
      useTabInfo:()=>({tab}),useStore:select=>select(empty),load,retainTab:vi.fn(),t:key=>key,actions:{},
    });
    try{
      const [tabId,revision,file,signal,loaded,failed]=load.mock.calls[0];
      expect([tabId,revision,file,loaded,failed]).toEqual([tab.id,1,{sessionId:'s',path:'report.doc'},first.loaded,first.failed]);
      await view.update({content:request(1)});
      expect(load).toHaveBeenCalledTimes(1);
      await view.update({content:replacement});
      expect(signal.aborted).toBe(true);
      expect(load).toHaveBeenCalledTimes(2);
      const failure={...empty,byTab:{[tab.id]:{revision:2,failure:{code:'unavailable',message:'Conversion unavailable'}}}};
      await view.update({useStore:select=>select(failure)});
      expect(load.mock.calls[1][3].aborted).toBe(true);
      expect(host.querySelector('[data-textpreview-failed]').textContent).toContain('Conversion unavailable');
      await change(original,()=>host.querySelector('button').click());
      expect(retry).toHaveBeenCalledOnce();
    }finally{await view.destroy();host.remove();}
  });
  windows(platform+' opens font details outside the toolbar and restores focus on Escape',async()=>{
    vi.stubGlobal('ResizeObserver',class {observe(){} disconnect(){}});
    const host=document.body.appendChild(document.createElement('div'));
    const view=await attach(original,ReferenceNotice,FontNotice,host,{
      fonts:['Missing Serif'],t:key=>key,Portal:(original?referencePortal:createDocumentPortal)(document),
    });
    try{
      const trigger=host.querySelector('button');
      await change(original,()=>trigger.click());
      const dialog=document.getElementById(trigger.getAttribute('aria-controls'));
      expect(host.contains(dialog)).toBe(false);
      expect(dialog.textContent).toContain('Missing Serif');
      expect(document.activeElement).toBe(dialog);
      await change(original,()=>dialog.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true})));
      expect(document.activeElement).toBe(trigger);
      expect(trigger.getAttribute('aria-expanded')).toBe('false');
      await change(original,()=>trigger.click());
      await change(original,()=>document.body.dispatchEvent(new Event('pointerdown',{bubbles:true})));
      expect(document.querySelector('[role=dialog]')).toBeNull();
      await view.update({fonts:[]});
      expect(host.querySelector('button')).toBeNull();
    }finally{await view.destroy();host.remove();vi.unstubAllGlobals();}
  });
  windows(platform+' disposes the previous PDF, ignores its late failure and retries the current bytes',async()=>{
    const host=document.body.appendChild(document.createElement('div'));
    const tab={id:'pdf',signal:new AbortController().signal},sessions=[];
    pdf.open.mockReset().mockImplementation((data,signal)=>{
      const pending=Promise.withResolvers(),dispose=vi.fn();
      sessions.push({data,signal,dispose,reject:pending.reject});
      return {document:pending.promise,dispose};
    });
    const bytes=value=>({kind:'bytes',data:Uint8Array.of(value)});
    const first=bytes(1),second=bytes(2);
    const view=await attach(original,ReferencePdf,PdfBody,host,{
      content:first,useTabInfo:()=>({tab}),useStore:select=>select({byTab:{}}),
      retainTab:vi.fn(),actions:{page:vi.fn(),zoom:vi.fn()},t:key=>key,
      loading:original?'loading':createRawSnippet(()=>({render:()=>'<span>loading</span>'})),
    });
    try{
      expect(host.textContent).toBe('loading');
      await view.update({content:second});
      expect(sessions).toHaveLength(2);
      expect(sessions[0].dispose).toHaveBeenCalledOnce();
      expect(sessions[0].signal.aborted).toBe(true);
      await change(original,()=>sessions[0].reject(Error('old')));
      expect(host.textContent).toBe('loading');
      await change(original,()=>sessions[1].reject(Object.assign(Error('password'),{name:'PasswordException'})));
      expect(host.querySelector('[role=alert]').textContent).toContain('password');
      await change(original,()=>host.querySelector('button').click());
      expect(host.textContent).toBe('loading');
      expect(sessions[2].data).toBe(second.data);
      expect(sessions[1].signal.aborted).toBe(true);
    }finally{await view.destroy();host.remove();}
    expect(sessions.at(-1).dispose).toHaveBeenCalledOnce();
  });
  windows(platform+' displays transient zoom, clears it on commit and clamps toolbar steps',async()=>{
    const host=document.body.appendChild(document.createElement('div')),onZoom=vi.fn();
    const view=await attach(original,ReferenceControls,Controls,host,{zoom:1,visible:true,labels,onZoom,onActiveChange:vi.fn()},true);
    try{
      await change(original,()=>view.handle().showZoom(0.8));
      expect(button(host,labels.menu).textContent).toContain('80%');
      await view.update({zoom:2});
      await view.update({zoom:1});
      expect(button(host,labels.menu).textContent).toContain('100%');
      await change(original,()=>button(host,labels.into).click());
      expect(onZoom).toHaveBeenLastCalledWith(1.25);
      await view.update({zoom:4});
      expect(button(host,labels.into).disabled).toBe(true);
      await view.update({zoom:0.25});
      expect(button(host,labels.out).disabled).toBe(true);
    }finally{await view.destroy();host.remove();}
  });

  windows(platform+' hands scrollport ownership to the new tab signal and cancels pending pinch commits',async()=>{
    const host=document.body.appendChild(document.createElement('div'));
    const previous=new AbortController(),next=new AbortController(),commit=vi.fn(),firstRef=vi.fn(),nextRef=vi.fn();
    const on=vi.spyOn(previous.signal,'addEventListener'),off=vi.spyOn(previous.signal,'removeEventListener');
    vi.useFakeTimers();
    const view=await attach(original,ReferenceViewport,Viewport,host,{
      preference:{kind:'fixed',scale:1},intrinsicWidth:500,labels,signal:previous.signal,
      scrollportRef:firstRef,onPreference:commit,
    });
    try{
      const node=host.querySelector('[data-document-zoom-scrollport]');
      expect(firstRef).toHaveBeenCalledWith(node);
      const wheel=new WheelEvent('wheel',{ctrlKey:true,deltaY:-25,cancelable:true,bubbles:true});
      await change(original,()=>node.dispatchEvent(wheel));
      expect(wheel.defaultPrevented).toBe(true);
      expect(commit).not.toHaveBeenCalled();
      await view.update({signal:next.signal,scrollportRef:nextRef});
      expect(firstRef).toHaveBeenLastCalledWith(null);
      expect(nextRef).toHaveBeenLastCalledWith(node);
      expect(off).toHaveBeenCalledWith('abort',on.mock.calls.find(([type])=>type==='abort')[1]);
      await change(original,()=>vi.advanceTimersByTimeAsync(121));
      expect(commit).not.toHaveBeenCalled();
      await change(original,()=>node.dispatchEvent(new WheelEvent('wheel',{ctrlKey:true,deltaY:-20,cancelable:true,bubbles:true})));
      await change(original,()=>vi.advanceTimersByTimeAsync(120));
      expect(commit).toHaveBeenCalledTimes(1);
      expect(commit.mock.calls[0][0].kind).toBe('fixed');
      const plainScroll=new WheelEvent('wheel',{deltaY:10,bubbles:true,cancelable:true});
      await change(original,()=>node.dispatchEvent(plainScroll));
      expect(plainScroll.defaultPrevented).toBe(false);
    }finally{await view.destroy();host.remove();vi.useRealTimers();}
  });

  windows(platform+' preserves the static SVG image, selected file and menu address until its bytes change',async()=>{
    const host=document.body.appendChild(document.createElement('div'));
    let seq=0;
    const create=vi.fn(()=>'blob:preview-'+ ++seq), revoke=vi.fn(),menu=vi.fn();
    const desc=new Map(['createObjectURL','revokeObjectURL'].map(key=>[key,Object.getOwnPropertyDescriptor(URL,key)]));
    Object.defineProperty(URL,'createObjectURL',{value:create,configurable:true});
    Object.defineProperty(URL,'revokeObjectURL',{value:revoke,configurable:true});
    vi.spyOn(HTMLElement.prototype,'clientWidth','get').mockReturnValue(100);
    const controller=new AbortController(),store={byTab:{}};
    const useContextMenu=()=>({getTriggerProps:target=>({onContextMenu:()=>menu(target)})});
    let view;
    try{
      view=await attach(original,ReferenceImage,Image,host,{
        useContextMenu,useTabInfo:()=>({tab:{id:'a',signal:controller.signal}}),useStore:select=>select(store),
        fileDrag:{prepare:vi.fn(),reportFailure:vi.fn()},actions:{zoom:vi.fn()},retainTab:vi.fn(),
        resourceAddress:'dsh-resource://file/session/test/folder%20name/photo.SVG',sessionId:'test',
        content:{kind:'bytes',data:new Uint8Array([1,2,3])},scrollportRef:vi.fn(),t:translate,
      });
      const img=host.querySelector('img[alt="Image preview: photo.SVG"]');
      expect(img?.getAttribute('src')).toBe('blob:preview-1');
      const source=create.mock.calls[0][0];
      expect([source.name,source.type,source.size]).toEqual(['photo.SVG','image/svg+xml',3]);
      expect(img.parentElement.hidden).toBe(true);
      Object.defineProperty(img,'naturalWidth',{value:200});
      await change(original,()=>img.dispatchEvent(new Event('load')));
      expect(img.parentElement.hidden).toBe(false);
      expect(button(host,labels.menu).textContent).toContain('38%');
      await change(original,()=>img.dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true})));
      expect(menu).toHaveBeenCalledWith({kind:'image',value:{sessionId:'test',path:'folder name/photo.SVG',url:'blob:preview-1',mediaType:'image/svg+xml'}});
      await view.update({content:{kind:'bytes',data:new Uint8Array([4])}});
      expect(host.querySelector('img')).not.toBe(img);
      expect(revoke.mock.calls).toEqual([['blob:preview-1']]);
      await change(original,()=>host.querySelector('img').dispatchEvent(new Event('error')));
      expect(host.querySelector('[role="alert"]').textContent).toBe(en.failed);
      await view.update({content:{kind:'text',text:'',pages:[],eof:true}});
      expect(host.querySelector('[role="alert"]').textContent).toBe(en.unsupported);
      expect(revoke.mock.calls).toEqual([['blob:preview-1'],['blob:preview-2']]);
      expect(host.querySelector('iframe,object,embed')).toBeNull();
    }finally{
      await view?.destroy();host.remove();vi.restoreAllMocks();
      for(const [key,value] of desc){if(value)Object.defineProperty(URL,key,value);else Reflect.deleteProperty(URL,key);}
    }
  });
}

windows('code appends lines in the same scrollport, keeps filename language and releases its ref on byte delivery',async()=>{
  const host=document.body.appendChild(document.createElement('div')),scrollportRef=vi.fn();
  const content=text=>({kind:'text',text,pages:[{offset:1,text,lines:text.split('\n').length}],eof:false});
  const view=mountComponent(Code,host,{resourceAddress:'dsh-resource://file/session/test/folder/a%20b.TS',
    content:content('const a = 1'),wrap:false,scrollportRef,t:key=>key});
  try{
    const block=host.querySelector('.md-code-block'),scrollport=host.querySelector('[data-code-block-content]');
    expect(host.textContent).toContain('typescript');
    expect(scrollportRef.mock.calls).toEqual([[scrollport]]);
    expect(block.dataset.codeWrap).toBe('false');
    await view.update({wrap:true,content:content('const a = 1\nconst b = 2')});
    expect(host.querySelector('.md-code-block')).toBe(block);
    expect(block.dataset.codeWrap).toBe('true');
    expect(scrollport.textContent).toContain('const b = 2');
    expect(host.querySelector('[data-code-block-content]')).toBe(scrollport);
    expect(scrollportRef.mock.calls).toEqual([[scrollport]]);
    await view.update({content:{kind:'bytes',data:new Uint8Array()}});
    expect(host.querySelector('.md-code-block')).toBeNull();
    expect(scrollportRef.mock.calls).toEqual([[scrollport],[null]]);
  }finally{await view.destroy();host.remove();}
});

