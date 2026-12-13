import {expect, it, vi} from 'vitest';
import Ledger from './TrajectoryLedger.svelte';
import {mountComponent} from '../../../tools/ui-test/mount.svelte.js';

const windows = it.runIf(process.platform === 'win32');
const user = seq => ({kind:'user', seq, time:seq, source:null, content:[{type:'text',text:'prompt ' + seq}]});
const snapshot = eventNodes => ({eventNodes,requests:[],runningCalls:[],partial:null,systemPrompts:[]});

function setup(props) {
  const height = vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get').mockImplementation(function () {
    return this.hasAttribute('data-trajectory-scroll') ? 600 : 0;
  });
  const original = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'scrollTo');
  const scrollTo = vi.fn();
  Object.defineProperty(HTMLElement.prototype, 'scrollTo', {configurable:true,value:scrollTo});
  const host = document.body.appendChild(document.createElement('div'));
  let view;
  function restore() {
    height.mockRestore();
    if (original) Object.defineProperty(HTMLElement.prototype, 'scrollTo', original);
    else delete HTMLElement.prototype.scrollTo;
    host.remove();
  }
  try {
    view = mountComponent(Ledger, host, {language:'en', ...props});
    const pane = host.querySelector('[data-trajectory-scroll]');
    return {host,pane,view,scrollTo, async close() { try { await view.destroy(); } finally { restore(); } }};
  } catch (error) {
    restore();
    throw error;
  }
}

// Pinned views.client.spec.tsx uses 5,000 resident nodes and a 50-node
// page. table.client.spec.tsx exercises overscan and a content-only update.
windows('opens the last resident page, retains appended events, and only mounts viewport rows', async () => {
  const nodes = Array.from({length:5000}, (_, i) => user(i + 1));
  const remote = vi.fn(() => Promise.resolve(false));
  const {host,pane,view,scrollTo,close} = setup({snapshot:snapshot(nodes),loadOlder:remote});
  const count = () => pane.querySelector('[role=table]').getAttribute('aria-rowcount');
  const currentRows = () => pane.querySelectorAll('[data-virtual-position]');
  try {
    await expect.poll(count).toBe('51');
    await expect.poll(() => currentRows().length).toBeGreaterThan(0);
    expect(currentRows().length).toBeLessThan(50);
    pane.querySelector('[data-history-load] button').click();
    await expect.poll(count).toBe('101');
    expect(remote).not.toHaveBeenCalled();
    const appended = [...nodes, user(5001)];
    view.update({snapshot:snapshot(appended)});
    await expect.poll(count).toBe('102');

    pane.scrollTop = 2400;
    pane.dispatchEvent(new Event('scroll'));
    await expect.poll(() => Number(currentRows()[0]?.dataset.virtualPosition)).toBeGreaterThan(0);
    expect(pane.querySelector('[data-virtual-spacer=top]')).toBeTruthy();
    const position = Number(currentRows()[0].dataset.virtualPosition);
    const seq = 4901 + position;
    scrollTo.mockClear();
    const changed = appended.map(node => node.seq !== seq ? node : {...node,content:[{type:'text',text:'updated visible prompt'}]});
    view.update({snapshot:snapshot(changed)});
    await expect.poll(() => host.querySelector('[data-virtual-position="' + position + '"]')?.textContent)
      .toContain('updated visible prompt');
    expect(scrollTo).not.toHaveBeenCalled();
    expect(remote).not.toHaveBeenCalled();
  } finally { await close(); }
});

windows('coalesces near-top reads and restores the anchor when the last page turns virtualization off', async () => {
  let complete;
  const remote = vi.fn(() => new Promise(resolve => { complete = resolve; }));
  const {pane,view,close} = setup({snapshot:snapshot([user(2)]),hasMore:true,loadOlder:remote});
  try {
    let height = 200;
    Object.defineProperties(pane,{
      clientHeight:{configurable:true,get:() => 100},scrollHeight:{configurable:true,get:() => height},
    });
    pane.scrollTop = 0;
    pane.dispatchEvent(new Event('scroll'));
    pane.dispatchEvent(new Event('scroll'));
    await expect.poll(() => remote.mock.calls.length).toBe(1);
    expect(pane.querySelector('[data-history-load] button').disabled).toBe(true);
    height = 260;
    view.update({snapshot:snapshot([user(1),user(2)]),hasMore:false});
    complete(true);
    await expect.poll(() => pane.scrollTop).toBe(60);
    expect(pane.querySelector('[data-virtual-position]')).toBeNull();
    expect(pane.querySelectorAll('[data-record-position]').length).toBe(2);
    expect(remote).toHaveBeenCalledOnce();
  } finally { await close(); }
});
