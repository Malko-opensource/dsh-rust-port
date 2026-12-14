import React,{act} from 'react';
import {createRoot} from 'react-dom/client';
import {flushSync} from 'svelte';
import {afterEach,beforeAll,describe,expect,it,vi} from 'vitest';
import {mountComponent} from './mount.svelte.js';
import {Menu as ReactMenu} from '../../upstream/adapters/packages/client/ui-primitives/src/client/Menu.tsx';
import {Toast as ReactToast} from '../../upstream/adapters/packages/client/ui-primitives/src/client/Toast.tsx';
import {ConnectionIndicator as ReactConnection} from '../../upstream/adapters/packages/client/ui-primitives/src/client/ConnectionIndicator.tsx';
import * as reactChannel from '../../upstream/adapters/packages/client/ui-settings-general/src/client/DesktopChannelRow.tsx';
import Menu from '../../app/src/primitives/Menu.svelte';
import Toast from '../../app/src/primitives/Toast.svelte';
import ConnectionIndicator from '../../app/src/primitives/ConnectionIndicator.svelte';
import * as portChannel from '../../app/src/settings-views/DesktopChannelRow/index.js';

const releases=[];
beforeAll(()=>{globalThis.IS_REACT_ACT_ENVIRONMENT=true;});
afterEach(async()=>{
  while(releases.length) await releases.pop()();
  document.body.replaceChildren();
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});
for(const [framework,Popup,Banner,Connection,Channel] of [
  ['React',ReactMenu,ReactToast,ReactConnection,reactChannel],['Svelte',Menu,Toast,ConnectionIndicator,portChannel],
])describe(framework+' popup behavior',()=>{
  const react=framework==='React',dispatch=react?act:flushSync;
  function mount(Component,props) {
    const target=document.createElement('div');
    document.body.append(target);
    if(!react) {
      const handle=mountComponent(Component,target,props);
      releases.push(handle.destroy);
      return {target,update:handle.update};
    }
    const root=createRoot(target);
    releases.push(()=>act(()=>root.unmount()));
    const update=next=>{props={...props,...next};act(()=>root.render(React.createElement(Component,props)));};
    update({});
    return {target,update};
  }
  const key=name=>dispatch(()=>{document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:name,bubbles:true,cancelable:true}));});
  const button=text=>[...document.querySelectorAll('button')].find(node=>node.textContent===text);
  it('changes a channel by keyboard, returns focus and keeps the native choice pending',async()=>{
    const select=vi.fn();
    const read=(record)=>f=>f(record);
    const state={channel:'stable',unlocked:true,changing:false};
    const app=mount(Channel.DesktopChannelRow,{useChannel:read({state,failed:false}),select,t:key=>key});
    const trigger=app.target.querySelector('[aria-haspopup="menu"]');
    dispatch(()=>{trigger.focus();trigger.click();});
    expect(document.body.querySelector('[role="menu"]')).toBeTruthy();
    expect(trigger.closest('[role="group"]').querySelector('[role="menu"]')).toBeNull();
    key('End');
    expect(document.activeElement.textContent).toBe('desktop.channel.nightly');
    key('Tab');await Promise.resolve();
    expect(select).toHaveBeenCalledWith('nightly');
    expect(document.querySelector('[role="menu"]')).toBeNull();
    expect(document.activeElement).toBe(trigger);
    app.update({useChannel:read({state,pending:'nightly',failed:false})});
    expect(trigger.disabled).toBe(true);expect(trigger.textContent).toBe('desktop.channel.nightly');
    app.update({useChannel:read({failed:true})});
    expect(app.target.querySelector('[role="alert"]').textContent).toBe('desktop.channel.readError');
  });

  it('measures a child as a narrow page then recovers parent focus and search activation',async()=>{
    vi.stubGlobal('ResizeObserver',class {observe() {} disconnect() {}});
    vi.stubGlobal('innerWidth',800);
    vi.spyOn(HTMLElement.prototype,'offsetWidth','get').mockReturnValue(1300);
    const selected=vi.fn();
    const children=[{id:'other',label:'Child'}];
    const app=mount(Popup,{open:true,portal:true,items:[{id:'parent',label:'Group',submenu:children},{id:'leaf',label:'Leaf'}],
      submenuBackLabel:'Back',onSelect:selected,onClose:()=>{}});
    const parent=button('Group');
    dispatch(()=>{parent.focus();parent.click();});
    await vi.waitFor(()=>expect(document.querySelector('[data-submenu-layout="page"]')).toBeTruthy());
    expect(document.activeElement).toBe(button('Child'));
    expect(document.querySelector('[data-menu-back]').textContent).toBe('Back');
    key('ArrowLeft');
    await vi.waitFor(()=>expect(button('Child')).toBeUndefined());
    expect(document.activeElement).toBe(parent);
    app.update({search:{value:'',label:'Find',onChange:()=>{}},items:[{id:'disabled',label:'Off',disabled:true},{id:'ok',label:'Enabled'}]});
    const input=document.querySelector('[role="searchbox"]');
    dispatch(()=>input.focus());
    key('Enter');expect(selected).toHaveBeenCalledWith('ok');
  });

  it('replacing completion callbacks keeps the original hold, replacing notices starts a new one',()=>{
    vi.useFakeTimers();
    const first=vi.fn(),second=vi.fn();
    const anchor=document.createElement('div');
    anchor.getBoundingClientRect=()=>({left:26,width:40});
    const banner=mount(Banner,{text:'saved',anchor,holdMs:17,onDone:first});
    const alert=document.querySelector('[role="alert"]');
    expect(alert.parentNode).toBe(document.body);
    expect(alert.style.left).toBe('46px');
    dispatch(()=>{vi.advanceTimersByTime(500);});
    banner.update({onDone:second});
    dispatch(()=>{vi.advanceTimersByTime(516);});
    expect(second).not.toHaveBeenCalled();
    dispatch(()=>{vi.advanceTimersByTime(1);});
    expect(second).toHaveBeenCalledTimes(1);expect(first).not.toHaveBeenCalled();

    const dismiss=vi.fn(),openConfiguration=vi.fn();
    const useChannel=(sequence,outcome)=>select=>select({notice:{sequence,outcome}});
    const view=mount(Channel.DesktopChannelToast,{dismiss,openConfiguration,t:key=>key,useChannel:useChannel(1,'configuration')});
    dispatch(()=>button('desktop.channel.details').click());
    expect(openConfiguration).toHaveBeenCalledTimes(1);
    dispatch(()=>{vi.advanceTimersByTime(5000);});
    view.update({useChannel:useChannel(2,'applied')});
    expect(button('desktop.channel.details')).toBeUndefined();
    dispatch(()=>{vi.advanceTimersByTime(4000);});
    expect(dismiss.mock.calls).toEqual([[2]]);
    dispatch(()=>{vi.advanceTimersByTime(8000);});
    expect(dismiss.mock.calls).toEqual([[2]]);
  });

  it('cancels an in-flight exit when a new connection state arrives',()=>{
    vi.useFakeTimers();
    const retry=vi.fn();
    const app=mount(Connection,{state:'disconnected',disconnectedLabel:'Off',connectingLabel:'Connecting',recoveredLabel:'Online',
      reconnectActionLabel:'Retry',restartActionLabel:'Restart',onReconnect:retry});
    app.update({state:undefined});
    dispatch(()=>{vi.advanceTimersByTime(100);});
    app.update({state:'connecting'});
    dispatch(()=>{vi.advanceTimersByTime(100);});
    const trigger=app.target.querySelector('button');
    expect(trigger.getAttribute('aria-label')).toBe('Restart');
    dispatch(()=>trigger.click());expect(retry).toHaveBeenCalledTimes(1);
    app.update({state:'recovered'});
    expect(app.target.querySelector('[role="status"]').textContent).toBe('Online');
    app.update({state:undefined});
    dispatch(()=>{vi.advanceTimersByTime(150);});
    expect(app.target.querySelector('[role="status"]')).toBeNull();
  });
});
