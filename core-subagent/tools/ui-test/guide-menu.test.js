import {it,expect,vi} from 'vitest';
import {flushSync} from 'svelte';
import GuideMoreMenu from '../../app/src/GuideMoreMenu.svelte';
import SidebarTab from '../../app/src/SidebarTab.svelte';
import Probe from './SlotProbe.svelte';
import {installProductServices} from '../../app/src/product-services.js';
import {tabSeats} from '../../app/src/guide-slots.js';
import {GUIDE_ID} from '../../app/src/client-modules/packages/client/ui-sidebar-right/src/client/tabs/guide/definition.js';
import {mountComponent} from './mount.svelte.js';

it.runIf(process.platform==='win32')('tracks card and guide overrides, and opens and dismisses the registered Guide action menu',async()=>{
  const services=installProductServices(undefined,{connect:()=>()=>{}});
  await services.ready();
  const {ctx,sidebar}=services, startSession=vi.fn(), openList=vi.fn();
  const before=localStorage.getItem('dsh.sessions.current');
  const target=document.createElement('div');document.body.append(target);
  const releases=[];let view;
  try {
    // Supply the original plugin prerequisites on the test host; selection and
    // action dispatch use its real Cordis registration, locale and slot caches.
    ctx.provide('uiWorkspace',{startSession});
    ctx.provide('pluginNavigation',{openList});
    releases.push(ctx.slots.register({name:'root',children:tabSeats},Probe));
    const host=ctx.slots.hostFace(), body='sidebar.right.pane.tab';
    await vi.waitFor(()=>expect(host.entriesOfSlot('sidebar.right.tab.guide.actions').some(e=>e.options.id==='entry-customization')).toBe(true));
    await vi.waitFor(()=>expect(ctx.sidebarRightTabs.guide().length).toBeGreaterThan(0));
    sidebar.select('guide-menu');
    ctx.sidebarRight.openTab('guide');
    const record=sidebar.record('guide-menu'), layout=record.store.getSnapshot().bySession[record.id].layout;
    const tab=Object.values(layout.tabs).find(t=>t.kind==='guide');
    view=mountComponent(SidebarTab,target,{record,slotHost:host,ctx,entry:host.entriesOfSlot(body).find(e=>e.options.key===GUIDE_ID),tab,layout,selected:true});
    const card=ctx.sidebarRightTabs.guide()[0];
    const releaseCard=ctx.slots.register({name:'sidebar.right.tab.guide.entry',key:card.providerId},Probe);
    await vi.waitFor(()=>expect(target.querySelector('[data-slot="sidebar.right.tab.guide.entry"] b')).toBeTruthy());
    releaseCard();
    await vi.waitFor(()=>expect(target.querySelector('[data-sidebar-right-guide-entry]')).toBeTruthy());
    const releaseReplacement=ctx.slots.register({name:'sidebar.right.tab.guide',select:()=> 'replacement'},Probe);
    await vi.waitFor(()=>expect(target.querySelector('b')?.textContent).toBe('replacement'));
    releaseReplacement();
    await vi.waitFor(()=>expect(target.querySelector('[aria-haspopup="menu"]')).toBeTruthy());
    const trigger=target.querySelector('[aria-haspopup="menu"]');
    const menu=()=>document.body.querySelector('[role="menu"]');
    expect(trigger.getAttribute('aria-expanded')).toBe('false');
    trigger.click();trigger.click();
    flushSync();
    expect(trigger.getAttribute('aria-expanded')).toBe('false');
    expect(menu()).toBeNull();
    trigger.focus();trigger.click();
    await vi.waitFor(()=>expect(menu()?.querySelectorAll('[role="menuitem"]').length).toBe(2));
    expect(trigger.getAttribute('aria-expanded')).toBe('true');
    expect(target.contains(menu())).toBe(false);
    expect(menu().hasAttribute('data-match-anchor-width')).toBe(true);
    expect(document.activeElement).toBe(menu().querySelector('button'));
    const key=name=>document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:name,bubbles:true,cancelable:true}));
    key('Escape');
    await vi.waitFor(()=>expect(menu()).toBeNull());
    expect(document.activeElement).toBe(trigger);
    trigger.click(); await vi.waitFor(()=>expect(menu()).toBeTruthy());
    key('End');key('Tab');
    await vi.waitFor(()=>expect(startSession).toHaveBeenCalledTimes(1));
    expect(startSession.mock.calls[0][0]).toBeUndefined();
    expect(startSession.mock.calls[0][1]).toMatchObject({agentPreset:'cordis',whenDraftExists:'append',prompt:expect.any(String)});
    expect(openList).not.toHaveBeenCalled();
    await vi.waitFor(()=>expect(menu()).toBeNull());
    expect(document.activeElement).toBe(trigger);
    trigger.click();await vi.waitFor(()=>expect(menu()).toBeTruthy());
    target.hidden=true;
    await vi.waitFor(()=>expect(menu()).toBeNull());
    expect(document.querySelector('[data-menu-backing]')).toBeNull();
  } finally {
    if(view) await view.destroy();
    flushSync(()=>{for(const release of releases.reverse())release();});await services.dispose();target.remove();
    if(before===null)localStorage.removeItem('dsh.sessions.current');else localStorage.setItem('dsh.sessions.current',before);
  }
});


it.runIf(process.platform==='win32')('constructs the closed Guide slot with current callbacks and retires the old owner',async()=>{
  const target=document.createElement('div');
  const renderSlot=vi.fn((slotKey,owner)=>({slotKey,owner}));
  const first=vi.fn(),second=vi.fn(),entries=[];
  const view=mountComponent(GuideMoreMenu,target,{label:'one',entries,onOpen:first,onPinnedChange:vi.fn(),renderSlot});
  let retired=false;
  try {
    expect(renderSlot).toHaveBeenCalledTimes(1);
    const [seat,before]=renderSlot.mock.calls[0];
    expect(seat).toBe('sidebar.right.tab.guide.actions');
    expect(before.onOpen).toBe(first);
    view.update({label:'two',onOpen:second});
    expect(renderSlot).toHaveBeenCalledTimes(2);
    const [,after]=renderSlot.mock.lastCall;
    expect(after.onOpen).toBe(second);
    expect(after.onDismiss).not.toBe(before.onDismiss);
    expect(target.querySelector('button').getAttribute('aria-label')).toBe('two');
    await view.destroy();retired=true;
    flushSync(()=>before.onDismiss());
    expect(renderSlot).toHaveBeenCalledTimes(2);
  } finally {if(!retired)await view.destroy();}
});
