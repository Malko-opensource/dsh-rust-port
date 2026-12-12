// @vitest-environment jsdom
// Port check of the client-ui-forge changes tab, its forge copy and filter lens: the original package's specs run unchanged with every module they reach replaced by its Svelte port (forge-swap.js, office-bridge.svelte.js); each spec file in its own describe.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-forge-changes-tab.test.js
// Baseline (the same file with the original modules): FORGE_ORIGINAL=1 npx vitest run --config ... client-ui-forge-changes-tab.test.js
import {afterAll,beforeEach,describe,expect,test,vi} from 'vitest';
// Every original module the specs reach, replaced by its port (forge-swap.js); FORGE_ORIGINAL=1 keeps the originals.
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/ChangesTab.tsx',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/ChangesTab.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/forge-copy.ts',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/forge-copy.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/lens-filter.ts',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/lens-filter.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/viewed-files.ts',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/viewed-files.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/lens-version.ts',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/lens-version.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/DiffFile.tsx',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/DiffFile.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/ReviewThread.tsx',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/ReviewThread.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/ReviewComposer.tsx',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/ReviewComposer.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/review-queue.ts',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/review-queue.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/section-reach.ts',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/section-reach.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/code-selection.ts',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/code-selection.ts',importOriginal)));
// The ported CSS modules hash their classes by path; the specs select by the original's classes, from the same CSS.
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/ChangesTab.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('ChangesTab.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/ReviewComposer.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('ReviewComposer.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/ReviewThreads.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('ReviewThreads.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/FileLabel.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('FileLabel.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/BaseMenu.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('BaseMenu.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/ChangedFiles.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('ChangedFiles.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/ReviewControls.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('ReviewControls.module.css')));
// The specs spy on the original section's inner component; ChangesView draws the port through a recorder that calls it.
// The specs' `vi.spyOn(DiffFile, 'type')` counts section draws; for the port it counts the changes of a section's props
// (DiffFileRecorder.svelte). It cannot see extra work inside the port's section (DiffBody, DiffLines) under unchanged
// props, which the parity tests (client-ui-forge-diff-file-parity.test.js) cover by DOM and log instead.
vi.mock('../../../app/src/experimental/client-ui-forge/DiffFile.svelte',importOriginal=>import('./forge-swap.js').then(m=>m.recordedDiffFile(importOriginal)));
// A spec's handlers return React elements where the ports' return slot requests.
vi.mock('../../../app/src/ForwardSlot.svelte',importOriginal=>import('./forge-swap.js').then(m=>m.forwardSlot(importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./forge-swap.js').then(m=>m.testing(importOriginal)));

test('the specs reach the ports',async()=>{
  const {baseline}=await import('./forge-swap.js');
  const tab=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/ChangesTab.tsx');
  const copy=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/forge-copy.ts');
  const queue=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/review-queue.ts');
  const ported=await import('../../../app/src/experimental/client-ui-forge/review-queue.js');
  expect(tab.ChangesTab.toString().includes('panelKey')).toBe(!baseline);
  expect(copy.useForgeCopy.name==='useBridge').toBe(!baseline);
  expect(queue.ReviewQueue===ported.ReviewQueue).toBe(!baseline);
});
const specs=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/*.client.spec.{ts,tsx}');
const spec=name=>specs[Object.keys(specs).find(path=>/\/([^/]+)\.client\.spec\.tsx?$/.exec(path)[1]===name)];
await import('../../../../dsh-rust-port-checks/original-841f76d/scripts/test-dom-environment.ts');
// That file registers its hooks with the original checkout's own copy of vitest, which this runner does not run, so its
// initial-size ResizeObserver (which tooltips need to place and show their bubble) is installed here the same way.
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
// It replaces parity.js's inert observer (which never reports), loaded with the swaps before the first case runs.
beforeEach(()=>{ Object.defineProperty(globalThis,'ResizeObserver',{configurable:true,writable:true,value:TestResizeObserver}); });
afterAll(()=>{ if(originalObserver===undefined) Reflect.deleteProperty(globalThis,'ResizeObserver'); else Object.defineProperty(globalThis,'ResizeObserver',originalObserver); });
// FORGE_SPECS=<name,...> runs only those spec files.
for(const name of process.env.FORGE_SPECS?.split(',') ?? ['changes-tab','forge-copy','extension-api']) describe(name,async()=>{await spec(name)();});
