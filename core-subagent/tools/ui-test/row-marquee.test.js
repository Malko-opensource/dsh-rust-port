import {expect,it,vi} from 'vitest';
import {mockIPC,clearMocks} from '@tauri-apps/api/mocks';
import {createWorkspaceViewStore} from '../../app/src/ported/packages/client/ui-workspace/src/client/stores.js';
import {en} from '../../app/src/ported/packages/client/ui-workspace/src/client/locales.ts';
import Sessions from '../../app/src/WorkspaceSessions.svelte';
import Probe from './MarqueeProbe.svelte';
import {mountComponent} from './mount.svelte.js';

const windows=it.runIf(process.platform==='win32');
const target=()=>document.body.appendChild(document.createElement('div'));
function geometry(text,scrollWidth,clientWidth) {
  Object.defineProperties(text,{scrollWidth:{value:scrollWidth,configurable:true},clientWidth:{value:clientWidth,configurable:true}});
}
function pointer(row,type,kind='mouse') {
  const event=new Event(type);
  Object.defineProperty(event,'pointerType',{value:kind});
  row.dispatchEvent(event);
}
const state=text=>[text.dataset.marquee,text.style.getPropertyValue('--dsh-marquee-range'),text.style.getPropertyValue('--dsh-marquee-duration')];

windows('a keyed workspace session measures its actual title only above the pinned overflow threshold',async()=>{
  const root=target();
  const items=['one','two'].map((id,i)=>({sessionId:id,updatedAt:2-i,blank:false,projections:{kind:'cached',asOfSeq:-1,values:{title:id}}}));
  mockIPC(name=>{
    if(name!=='list_workspace_sessions')throw Error(name);
    return JSON.stringify({items,pinnedSessionIds:[],archivedSessionIds:[],workspaces:[{workspaceId:'w',sessionIds:['one','two']}],
      orderSummaries:items.map(r=>({id:r.sessionId,updatedAt:r.updatedAt,blank:false}))});
  });
  let view;
  try {
    view=mountComponent(Sessions,root,{workspaceId:'w',workspaceView:createWorkspaceViewStore().create(),words:en,language:'en',base:{retry:'Retry'}});
    await vi.waitFor(()=>expect(root.querySelectorAll('[data-row-key]')).toHaveLength(2));
    const row=root.querySelector('[data-row-key="session:one"]'),other=root.querySelector('[data-row-key="session:two"]');
    const text=row.querySelector('button.title > span');
    expect(text.firstElementChild.textContent).toBe('one');
    geometry(text,188,180);pointer(row,'pointerenter');expect(state(text)).toEqual([undefined,'','']);
    pointer(row,'pointerleave');geometry(text,189,180);pointer(row,'pointerenter','touch');
    expect(state(text)).toEqual([undefined,'','']);pointer(row,'pointerenter');
    expect(state(text)).toEqual(['','9px','300ms']);
    expect(other.querySelector('[data-marquee]')).toBeNull();
    pointer(row,'pointerleave');expect(state(text)).toEqual([undefined,'','']);
  } finally {await view?.destroy();root.remove();clearMocks();}
});

windows('hold and pointer ownership follow the forwarded title ref across removal and remount',async()=>{
  const root=target(),view=mountComponent(Probe,root,{show:false});
  try {
    const row=root.querySelector('[role="row"]');
    pointer(row,'pointerenter');pointer(row,'pointerleave');
    view.update({show:true});const text=row.querySelector('[data-cell]');
    expect(text.classList.contains('cell')).toBe(true);
    geometry(text,300,200);view.update({hold:true});
    expect(state(text)).toEqual(['','100px','3333ms']);
    pointer(row,'pointerenter');pointer(row,'pointerleave');expect(text.hasAttribute('data-marquee')).toBe(true);
    view.update({hold:false});expect(text.hasAttribute('data-marquee')).toBe(false);
    pointer(row,'pointerenter');view.update({hold:true});view.update({hold:false});
    expect(text.hasAttribute('data-marquee')).toBe(true);
    view.update({show:false});pointer(row,'pointerleave');view.update({show:true,text:'Next'});
    const next=row.querySelector('[data-cell]');geometry(next,340,200);pointer(row,'pointerenter');
    expect(state(next)).toEqual(['','140px','4667ms']);
  } finally {await view.destroy();root.remove();}
});
