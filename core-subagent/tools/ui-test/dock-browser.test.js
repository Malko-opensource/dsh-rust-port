import React from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
import {SplitGlyph as SourceSplit,ZoneGlyph as SourceZone} from 'virtual:pinned-dock-artwork';
import {ZoneGlyph} from '../../app/src/projected-ui/packages/client/ui-dockkit/src/client/components/TabPanel/mounted.js';
import {BROWSER_ID} from '../../app/src/ported/packages/client/ui-sidebar-browser/src/client/definition.js';
import {tabSeats} from '../../app/src/guide-slots.js';
import { expect, it, vi } from 'vitest';
import { flushSync, tick } from 'svelte';
import {boundRenderSlot} from '../../app/src/slot-dispatch.js';
import SidebarSurface from '../../app/src/SidebarSurface.svelte';
import { installProductServices } from '../../app/src/product-services.js';
import { focusedNativeBrowser } from '../../app/src/native-browser-focus.js';
import { mountComponent } from './mount.svelte.js';

const {invoke} = vi.hoisted(() => ({invoke:vi.fn(async () => {})}));
vi.mock('@tauri-apps/api/core', () => ({
  invoke, Channel:class { constructor(callback){ this.onmessage = callback; } }
}));

it.skipIf(process.platform !== 'win32')('keeps the connected browser guest across pane and session moves, then retires a closed occurrence', async () => {
  const acquire=vi.fn(async () => ({lease:'dock-browser',partition:'dock-partition'}));
  const release=vi.fn(async () => {});
  vi.stubGlobal('dshDesktop',{protocolVersion:1,browser:{acquire,release,onOpenRequested:()=>()=>{}}});
  const services=installProductServices(undefined,{connect:()=>()=>{}});
  await services.ready();
  const {sidebar,ctx}=services, session='dock-session';
  let view;
  const root=document.createElement('div');
  document.body.append(root);
  try {
    ctx.slots.register({name:'root',children:{
      ...tabSeats
    }},SidebarSurface);
    await vi.waitFor(()=>expect(ctx.slots.entriesOfSlot('sidebar.right.pane.tab').some(e=>e.options.key === BROWSER_ID)).toBe(true));
    ctx.workspaces.list.replaceBaseline({items:[{workspaceId:'workspace',path:'C:/example',sessionIds:[session]}],
      archivedSessionIds:[],pinnedSessionIds:[]});
    sidebar.select(session);
    const record=sidebar.record(session), actions=record.store.actions;
    const layout=()=>record.store.getSnapshot().bySession[session].layout;
    const model=ctx.sidebarRight;
    model.openTab('browser');
    const source=Object.keys(layout().tabs)[0], initialPane=layout().rootId;
    const held=model.tabDomain.occurrence(session,{id:source});
    const slotHost=ctx.slots.hostFace();
    const renderSlot=boundRenderSlot(slotHost,slotHost.entriesOfSlot('root')[0]);
    view=mountComponent(SidebarSurface,root,{record,selected:true,ctx,slotHost,sidebar,renderSlot});
    const host=root.querySelector('[data-dockkit-content="'+source+'"]');
    const body=host.querySelector('[data-dockkit-pane-body]');
    const splitButton=root.querySelector('[data-dockkit-split-button]');
    expect(splitButton).toBeTruthy();
    expect(svgShape(splitButton.querySelector('svg'))).toEqual(sourceShape(SourceSplit,{}));
    const input=body.querySelector('input');
    input.value='https://example.test/';
    input.dispatchEvent(new Event('input',{bubbles:true}));
    await tick();
    input.form.dispatchEvent(new Event('submit',{cancelable:true,bubbles:true}));
    await vi.waitFor(()=>expect(invoke.mock.calls.filter(([name])=>name==='browser_attach')).toHaveLength(1));
    const guest=body.querySelector('[name="dock-browser"]');
    expect(guest).toBeTruthy();
    const frame=invoke.mock.calls.find(([name])=>name==='browser_attach')[1];
    frame.focus.onmessage({sequence:'1',focused:true});
    expect(focusedNativeBrowser(window,'dock-browser')).toBe(guest);
    input.value='unsubmitted address';
    input.dispatchEvent(new Event('input',{bubbles:true}));
    await tick();
    function sameGuest() {
      expect(root.querySelector('[data-dockkit-content="'+source+'"]')).toBe(host);
      expect(guest.isConnected).toBe(true);
      expect(guest.closest('[data-dockkit-content]')).toBe(host);
      expect(body.querySelector('input')).toBe(input);
      expect(input.value).toBe('unsubmitted address');
      expect(acquire).toHaveBeenCalledTimes(1);
      expect(release).not.toHaveBeenCalled();
    }
    flushSync(()=>actions.floatTab(session,source,{x:40,y:50,width:400,height:300}));
    expect(host.hasAttribute('data-dockkit-float')).toBe(true);
    sameGuest();
    flushSync(()=>host.querySelector('[data-dockkit-float-dock]').click());
    expect(host.dataset.dockkitPane).toBe(initialPane);
    sameGuest();
    let destination;
    flushSync(()=>actions.splitPane(session,initialPane,id=>{destination=id;}));
    expect(destination).toBeTruthy();
    flushSync(()=>actions.placeTab(session,source,destination,0));
    flushSync(()=>actions.focusTab(session,source));
    expect(host.dataset.dockkitPane).toBe(destination);
    sameGuest();
    // A native child has its own HWND. Its GotFocus must select the pane while
    // leaving the main document's activeElement alone.
    flushSync(()=>actions.focusPane(session,initialPane));
    const prior=document.activeElement;
    flushSync(()=>frame.focus.onmessage({sequence:'3',focused:true}));
    expect(layout().activePaneId).toBe(destination);
    expect(document.activeElement).toBe(prior);
    frame.focus.onmessage({sequence:'2',focused:false});
    expect(focusedNativeBrowser(window,'dock-browser')).toBe(guest);
    flushSync(()=>actions.setExpanded(session,false));
    sameGuest();
    expect(focusedNativeBrowser(window,'dock-browser')).toBeNull();
    flushSync(()=>actions.setExpanded(session,true));
    sidebar.select('background-switch');
    view.update({selected:false});
    expect(sidebar.record(session)).toBe(record);
    sameGuest();
    sidebar.select(session);
    view.update({selected:true});
    sameGuest();
    flushSync(()=>actions.closeTab(session,source));
    await vi.waitFor(()=>expect(release).toHaveBeenCalledTimes(1));
    expect(guest.isConnected).toBe(false);
    expect(held.signal.aborted).toBe(true);
    flushSync(()=>actions.undo(session));
    expect(model.tabDomain.occurrence(session,{id:source}).id).not.toBe(held.id);
  } finally {
    await view?.destroy(); await services.dispose();
    root.remove(); localStorage.clear(); invoke.mockClear(); vi.unstubAllGlobals();
  }
});


function svgShape(el){
  return [el.namespaceURI,el.localName,[...el.attributes].map(a=>[a.name,a.value]).sort(),[...el.children].map(svgShape)];
}
function sourceShape(original,props){
  const host=document.createElement('div');
  host.innerHTML=renderToStaticMarkup(React.createElement(original,props));
  return svgShape(host.firstElementChild);
}
it.runIf(process.platform==='win32')('every dock zone updates the existing SVG to the original frame and fill',async()=>{
  const host=document.body.appendChild(document.createElement('div'));
  const port=mountComponent(ZoneGlyph,host,{zone:'left'});
  const first=host.querySelector('svg');
  try{
    for(const zone of ['left','right','top','bottom','center']){
      port.update({zone});
      expect(host.querySelector('svg')).toBe(first);
      expect(svgShape(first)).toEqual(sourceShape(SourceZone,{zone}));
    }
  }finally{await port.destroy();host.remove();}
});
