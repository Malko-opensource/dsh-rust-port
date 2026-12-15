// @vitest-environment jsdom
// Port check of ui-session-panel (packages/client/ui-session-panel @ 841f76d) against app/src/session-panel: the original
// package's five DOM and logic specs run unchanged with every module they reach replaced by its port (session-panel-swap.js,
// office-bridge.svelte.js); each spec file in its own describe.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/session-panel.test.js
// Baseline (the same file with the original modules): SESSION_PANEL_ORIGINAL=1 npx vitest run --config ... session-panel.test.js
//
// One spec case is skipped in the port run, and only there: "shows titles and starts drags only for populated sections"
// mounts the bridged panel in the original React slot renderer, whose section bodies would then sit one React root
// wrapper deeper than the `.body > [data-slot]` the stylesheet's hiding rules select. session-panel-mount.test.js runs
// the same five cases through the product's own slot renderer and the same stylesheet.
import {afterAll,beforeEach,describe,expect,it,test,vi} from 'vitest';
const baseline=process.env.SESSION_PANEL_ORIGINAL==='1';
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/locale/lib/client.js',()=>import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/locale/src/client/index.ts'));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/index.ts',importOriginal=>import('./session-panel-swap.js').then(m=>m.swap('index.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/sections.ts',importOriginal=>import('./session-panel-swap.js').then(m=>m.swap('sections.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/visibility.ts',importOriginal=>import('./session-panel-swap.js').then(m=>m.swap('visibility.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/element-ids.ts',importOriginal=>import('./session-panel-swap.js').then(m=>m.swap('element-ids.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/SessionPanel.tsx',importOriginal=>import('./session-panel-swap.js').then(m=>m.swap('SessionPanel.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/SessionPanelToggle.tsx',importOriginal=>import('./session-panel-swap.js').then(m=>m.swap('SessionPanelToggle.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/ProjectRow.tsx',importOriginal=>import('./session-panel-swap.js').then(m=>m.swap('ProjectRow.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/PanelFold.tsx',importOriginal=>import('./session-panel-swap.js').then(m=>m.swap('PanelFold.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/PanelDetails.tsx',importOriginal=>import('./session-panel-swap.js').then(m=>m.swap('PanelDetails.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/EnvironmentSection.tsx',importOriginal=>import('./session-panel-swap.js').then(m=>m.swap('EnvironmentSection.tsx',importOriginal)));
vi.mock('../../../app/src/ForwardSlot.svelte',importOriginal=>import('./session-panel-swap.js').then(m=>m.specSlot(importOriginal)));
vi.mock('../../../app/src/FactoryOutlet.svelte',importOriginal=>import('./session-panel-swap.js').then(m=>m.specSlot(importOriginal)));
vi.mock('../../../app/src/primitives/modal-layer.ts',importOriginal=>import('./session-panel-swap.js').then(m=>m.modalLayer(importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./session-panel-swap.js').then(m=>m.testing(importOriginal)));

test('the specs reach the ports',async()=>{
  const index=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/index.ts');
  const register=await import('../../../app/src/session-panel/register.js');
  const sections=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/sections.ts');
  const ported=await import('../../../app/src/session-panel/sections.js');
  expect(index.apply===register.apply).toBe(!baseline);
  expect(sections.orderSections===ported.orderSections).toBe(!baseline);
});
// The original runs its DOM specs with scripts/test-dom-environment.ts, whose initial-size ResizeObserver is installed
// here the same way, over parity.js's inert one (the component spec stubs its own in its beforeEach).
class TestResizeObserver {
  constructor(callback) { this.callback = callback; this.targets = new Set(); }
  observe(target) {
    if (this.targets.has(target)) return;
    this.targets.add(target);
    const width = target instanceof HTMLElement ? target.offsetWidth : 0;
    const height = target instanceof HTMLElement ? target.offsetHeight : 0;
    const size = [{ inlineSize: width, blockSize: height }];
    this.callback([{ target, contentRect: new DOMRectReadOnly(0, 0, width, height), borderBoxSize: size, contentBoxSize: size, devicePixelContentBoxSize: size }], this);
  }
  unobserve(target) { this.targets.delete(target); }
  disconnect() { this.targets.clear(); }
}
const originalObserver=Object.getOwnPropertyDescriptor(globalThis,'ResizeObserver');
beforeEach(()=>{ Object.defineProperty(globalThis,'ResizeObserver',{configurable:true,writable:true,value:TestResizeObserver}); });
afterAll(()=>{ if(originalObserver===undefined) Reflect.deleteProperty(globalThis,'ResizeObserver'); else Object.defineProperty(globalThis,'ResizeObserver',originalObserver); });
// The one skipped case (see the head of this file): `it.each` is the specs' own vitest `it`, so the skip shows in the report.
const SKIPPED=/^shows titles and starts drags only for populated sections/;
if(!baseline) {
  const each=it.each;
  it.each=(cases)=>{
    const run=each.call(it,cases);
    return (name,fn,timeout)=>SKIPPED.test(name)?it.skip.each(cases)(name,fn,timeout):run(name,fn,timeout);
  };
}
// The stylesheet spec reads its file through a node `file:` URL and runs in session-panel-styles.test.js.
const specs=import.meta.glob(['../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/tests/*.spec.{ts,tsx}','!**/session-panel-styles.client.spec.ts']);
for(const [path,load] of Object.entries(specs)) describe(path.split('/').at(-1),async()=>{await load();});
