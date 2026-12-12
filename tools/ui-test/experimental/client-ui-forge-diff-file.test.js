// @vitest-environment jsdom
// Port check of the client-ui-forge diff section and saved comments: the original package's specs run unchanged with every module they reach replaced by its Svelte port (forge-swap.js, office-bridge.svelte.js); each spec file in its own describe.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-forge-diff-file.test.js
// Baseline (the same file with the original modules): FORGE_ORIGINAL=1 npx vitest run --config ... client-ui-forge-diff-file.test.js
import {describe,expect,test,vi} from 'vitest';
// Every original module the specs reach, replaced by its port (forge-swap.js); FORGE_ORIGINAL=1 keeps the originals.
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
// A spec's handlers return React elements where the ports' return slot requests.
vi.mock('../../../app/src/ForwardSlot.svelte',importOriginal=>import('./forge-swap.js').then(m=>m.forwardSlot(importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./forge-swap.js').then(m=>m.testing(importOriginal)));

test('the specs reach the ports',async()=>{
  const {baseline}=await import('./forge-swap.js');
  const diff=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/DiffFile.tsx');
  const queue=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/review-queue.ts');
  const ported=await import('../../../app/src/experimental/client-ui-forge/review-queue.js');
  expect(typeof diff.DiffFile==='function').toBe(!baseline);
  expect(queue.ReviewQueue===ported.ReviewQueue).toBe(!baseline);
});
const specs=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/*.client.spec.{ts,tsx}');
const spec=name=>specs[Object.keys(specs).find(path=>/\/([^/]+)\.client\.spec\.tsx?$/.exec(path)[1]===name)];
await import('../../../../dsh-rust-port-checks/original-841f76d/scripts/test-dom-environment.ts');
// FORGE_SPECS=<name,...> runs only those spec files.
for(const name of process.env.FORGE_SPECS?.split(',') ?? ['diff-review']) describe(name,async()=>{await spec(name)();});
