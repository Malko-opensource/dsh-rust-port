// @vitest-environment jsdom
// Port check of ui-action-cards (packages/client/ui-action-cards @ 841f76d) against app/src/action-cards: the original
// package's three specs run unchanged with every module they reach replaced by its Svelte port (action-cards-swap.js,
// office-bridge.svelte.js); each spec file in its own describe.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/action-cards.test.js
// Baseline (the same file with the original modules): ACTION_CARDS_ORIGINAL=1 npx vitest run --config ... action-cards.test.js
import {afterAll,beforeEach,describe,expect,test,vi} from 'vitest';
const baseline=process.env.ACTION_CARDS_ORIGINAL==='1';
/** The vi.mock factory of an original module: `port()` unless the run is the baseline. */
const swap=(importOriginal,port)=>baseline?importOriginal():port();
// The spec's '@deepseek-ai/dsh-client-locale/client' resolves to the package's built bundle (no tsconfig path names that
// subpath), which loads only through the app's module loader; the source entry is the same module.
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/locale/lib/client.js',()=>import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/locale/src/client/index.ts'));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-action-cards/src/client/index.ts',importOriginal=>swap(importOriginal,()=>import('./action-cards-swap.js').then(m=>m.index())));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-action-cards/src/client/Card.tsx',importOriginal=>swap(importOriginal,()=>import('./action-cards-swap.js').then(m=>m.card())));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-action-cards/src/client/SettingsRow.tsx',importOriginal=>swap(importOriginal,()=>import('./action-cards-swap.js').then(m=>m.settingsRow())));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./action-cards-swap.js').then(m=>m.testing(importOriginal)));

test('the specs reach the ports',async()=>{
  const index=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-action-cards/src/client/index.ts');
  const card=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-action-cards/src/client/Card.tsx');
  const register=await import('../../../app/src/action-cards/register.js');
  const hidden=await import('../../../app/src/action-cards/HiddenCardBlock.js');
  expect(index.inject===register.inject).toBe(!baseline);
  expect(card.HiddenCardBlock===hidden.HiddenCardBlock).toBe(!baseline);
});
// The original runs its DOM specs with scripts/test-dom-environment.ts, whose hooks register with the original checkout's
// own copy of vitest, which this runner does not run: its initial-size ResizeObserver (which the settings row's tooltip
// needs to place and show its bubble) is installed here the same way, over parity.js's inert one, which never reports.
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
const specs=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-action-cards/tests/*.spec.{ts,tsx}');
for(const [path,load] of Object.entries(specs)) describe(path.split('/').at(-1),async()=>{await load();});
