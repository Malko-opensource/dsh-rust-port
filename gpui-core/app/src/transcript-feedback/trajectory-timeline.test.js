import {expect, it, vi} from 'vitest';
import {flushSync} from 'svelte';
import Timeline from './TrajectoryTimeline.svelte';
import {mountComponent} from '../../../tools/ui-test/mount.svelte.js';
import {en} from '../client-modules/packages/client/ui-trajectory/src/client/locales.js';

const windows = it.runIf(process.platform === 'win32');
const t = (key, args) => en[key].replace(/\{(\w+)\}/g, (token, name) => args?.[name] ?? token);
const cells = Array.from({length:10}, (_,index) => ({index,kind:'message',text:'record ' + index,timeSeconds:1}));
const turns = data => [{turn:1,groups:[{title:'Step 1',cells:data}]}];

function mounted(props = {}) {
  const host = document.body.appendChild(document.createElement('div'));
  const onRangeChange = vi.fn(), onRecordFocus = vi.fn(), onRecordSelect = vi.fn();
  const view = mountComponent(Timeline, host, {t, turns:turns(cells), mode:'sequence', range:null,
    onRangeChange, onRecordFocus, onRecordSelect, ...props});
  const plot = host.querySelector('[role=group]');
  if (plot) vi.spyOn(plot, 'getBoundingClientRect').mockReturnValue({
    x:0,y:0,left:0,top:0,right:100,bottom:72,width:100,height:72,toJSON:() => ({}),
  });
  return {host,plot,view,onRangeChange,onRecordSelect,onRecordFocus,
    close:async () => {try { await view.destroy(); } finally { host.remove(); }}};
}

function send(target, event) {
  let allowed;
  flushSync(() => { allowed = target.dispatchEvent(event); });
  return allowed;
}
function pointer(target,type,x,id=1,button=0) {
  const event = new MouseEvent('pointer' + type, {bubbles:true,cancelable:true,clientX:x,button});
  Object.defineProperty(event, 'pointerId', {value:id});
  return send(target,event);
}
const wheel = (target,x,delta) => send(target,new WheelEvent('wheel',{bubbles:true,cancelable:true,clientX:x,deltaY:delta}));

windows('anchors wheel zoom to the pointer, pans with the right button, and follows selected records', async () => {
  const {host,plot,view,onRangeChange,close} = mounted();
  const domain = host.querySelector('[data-timeline-domain]');
  const style = name => domain.style.getPropertyValue('--trajectory-domain-' + name);
  const section = host.querySelector('section');
  try {
    expect(wheel(plot,50,-1000)).toBe(false);
    expect(style('width')).toBe('250%');
    view.update({selectedIndex:1});
    expect(style('left')).toBe('-25%');
    view.update({selectedIndex:8});
    expect(style('left')).toBe('-125%');
    pointer(plot,'down',50,2,2);
    expect(plot.dataset.panning).toBe('true');
    pointer(plot,'move',75,2);
    expect(style('left')).not.toBe('-125%');
    pointer(plot,'up',75,2,2);
    expect(plot.hasAttribute('data-panning')).toBe(false);
    expect(onRangeChange).not.toHaveBeenCalled();
    pointer(plot,'down',50,2,2);
    pointer(plot,'up',50,2,2);
    expect(onRangeChange).toHaveBeenCalledExactlyOnceWith(null);
    expect(wheel(host.querySelector('.labels'),50,1000)).toBe(false);
  } finally { await close(); }
  expect(wheel(section,50,-1000)).toBe(true);
});

windows('commits one range on release, cancels a draft, and distinguishes whitespace from a record', async () => {
  const {host,plot,onRangeChange,onRecordFocus,onRecordSelect,close} = mounted();
  try {
    wheel(plot,50,-1000);
    pointer(plot,'down',50);
    for (let i=0;i<24;i++) pointer(plot,'move',99);
    const overlays = [...plot.querySelectorAll('[data-dragging=true]')];
    expect(overlays).toHaveLength(2);
    expect(Number.parseFloat(overlays[0].style.getPropertyValue('--trajectory-selection-left'))).toBeLessThan(0);
    expect(onRangeChange).not.toHaveBeenCalled();
    pointer(plot,'up',99);
    const range = onRangeChange.mock.calls[0][0];
    expect(range.end-range.start).toBeGreaterThan(4);
    expect(range.end).toBeLessThanOrEqual(10);
    onRangeChange.mockClear();
    pointer(plot,'down',30);
    pointer(plot,'move',45);
    pointer(plot,'cancel',45);
    expect(plot.querySelector('[data-dragging]')).toBeNull();
    expect(onRangeChange).not.toHaveBeenCalled();
    pointer(plot,'down',61); pointer(plot,'up',61);
    expect(onRecordFocus).toHaveBeenCalledOnce();
    expect(onRecordSelect).not.toHaveBeenCalled();
    const button = host.querySelector('[data-timeline-record-index]');
    pointer(button,'down',25); pointer(plot,'up',25);
    expect(onRecordSelect).toHaveBeenCalledExactlyOnceWith(Number(button.dataset.timelineRecordIndex));
    expect(onRangeChange.mock.calls.at(-1)).toEqual([null]);
  } finally { await close(); }
});

windows('splits measured assistant time, opens its delayed tooltip, and coalesces earlier-page clicks', async () => {
  vi.useFakeTimers();
  vi.stubGlobal('ResizeObserver',class {observe(){} disconnect(){}});
  const measured = {index:1,kind:'message',startedAt:1000,timeSeconds:2,text:'assistant',
    assistantMetrics:{timingRecorded:true,stepStartTime:1000,firstTokenTime:1500,completedTime:3000}};
  let resolvePage;
  const onLoadEarlier = vi.fn(() => new Promise(resolve => {resolvePage=resolve;}));
  const {host,close} = mounted({turns:turns([measured]),mode:'duration',hasEarlierRecords:true,onLoadEarlier});
  try {
    const button = host.querySelector('[data-timeline-span=message]');
    expect(button.style.getPropertyValue('--trajectory-assistant-ttft')).toBe('25%');
    const earlier = host.querySelector('[data-earlier-history]');
    flushSync(() => { earlier.click();earlier.click(); });
    expect(onLoadEarlier).toHaveBeenCalledOnce();
    expect(earlier.getAttribute('aria-disabled')).toBe('true');
    pointer(button,'enter',10);
    flushSync(() => vi.advanceTimersByTime(499));
    expect(host.querySelector('[role=tooltip]')).toBeNull();
    flushSync(() => vi.advanceTimersByTime(1));
    expect(host.querySelector('[role=tooltip]').textContent).toContain('TTFT 500 ms');
    expect(host.querySelector('[role=tooltip]').textContent).toContain('Decoding 1,500 ms');
    resolvePage(true);
  } finally {
    await close();vi.unstubAllGlobals();vi.useRealTimers();
  }
});
