import {it,expect,vi} from 'vitest';
import {tick} from 'svelte';
import {mountComponent} from './mount.svelte.js';
import HtmlBody from '../../app/src/documents/HtmlBody.svelte';
import {createBasicHtmlDocument as referenceBasic} from '../../upstream/adapters/packages/client/ui-sidebar-documentpreview/src/client/html/basic-document.ts';
import {sessionFileAddress} from '../../app/src/ported/packages/util/workspace-path/src/index.ts';

const windows=it.runIf(process.platform==='win32');

windows('uses the source static document and releases an interactive frame on mode or file change',async()=>{
  const activeTab={id:'html-a',signal:new AbortController().signal};
  const host=document.body.appendChild(document.createElement('div'));
  const data=new TextEncoder().encode('<!doctype html><html><body><h1>현황</h1><p>42</p></body></html>');
  const retired=[];
  let issued=0;
  const OriginalURL=globalThis.URL;
  vi.stubGlobal('URL',class extends OriginalURL {
    static createObjectURL(){return 'blob:https://example.test/frame-'+(++issued);}
    static revokeObjectURL(url){retired.push(url);}
  });
  const source=(path)=>sessionFileAddress('s',path);
  const readRelated=vi.fn(),setResources=vi.fn();
  const props={resourceAddress:source('report.html'),content:{kind:'bytes',data},readRelated,
    useTabInfo:()=>({tab:activeTab}),useInteractivePreview:select=>select(false),
    addResource:vi.fn(),setResources,t:key=>key};
  let view;
  try{
    view=mountComponent(HtmlBody,host,props);
    const frame=()=>host.querySelector('iframe');
    expect(frame().getAttribute('srcdoc')).toBe(referenceBasic(data));
    expect(frame().getAttribute('sandbox')).toBe('');
    expect(frame().name).toBe('dsh-sidebar-html-html-a');
    expect(setResources).toHaveBeenCalledWith([]);
    expect(issued).toBe(0);
    const inert=frame();
    view.update({useInteractivePreview:select=>select(true)});
    await vi.waitFor(()=>expect(frame()?.getAttribute('src')).toBe('blob:https://example.test/frame-1'));
    expect(inert.isConnected).toBe(false);
    expect(frame().getAttribute('sandbox')).toBe('allow-scripts');
    expect(frame().hasAttribute('srcdoc')).toBe(false);
    view.update({resourceAddress:source('other.html')});
    await vi.waitFor(()=>expect(frame()?.getAttribute('src')).toBe('blob:https://example.test/frame-2'));
    expect(retired).toEqual(['blob:https://example.test/frame-1']);
    view.update({useInteractivePreview:props.useInteractivePreview});
    await tick();
    expect(retired).toEqual(['blob:https://example.test/frame-1','blob:https://example.test/frame-2']);
    expect(frame().getAttribute('srcdoc')).toBe(referenceBasic(data));
    expect(readRelated).not.toHaveBeenCalled();
    view.update({content:{kind:'text',text:'retired'}});
    expect(frame()).toBeNull();
  } finally {await view?.destroy();host.remove();vi.unstubAllGlobals();}
});
