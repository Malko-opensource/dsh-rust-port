// @vitest-environment jsdom
// Port check of the client-ui-office-frame-forwarding views: the original package's UI specs run unchanged with every module they reach replaced by its Svelte port (office-swap.js, office-bridge.svelte.js); each spec file in its own describe.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-office-view.test.js
// Baseline (the same file with the original modules): OFFICE_ORIGINAL=1 npx vitest run --config ... client-ui-office-view.test.js
import {beforeEach,describe,expect,test,vi} from 'vitest';
// Every original module the specs reach, replaced by its port (office-swap.js); OFFICE_ORIGINAL=1 keeps the originals.
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/View.tsx',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/View.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/DocumentSurface.tsx',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/DocumentSurface.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/Preview.tsx',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/Preview.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/RetainedViews.tsx',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/RetainedViews.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/SheetTabs.tsx',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/SheetTabs.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/PresentationAction.tsx',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/PresentationAction.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/service.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/service.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/mount.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/mount.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/primitives/use-floating-toolbar.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/primitives/use-floating-toolbar.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/useOfficeSelection.tsx',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/useOfficeSelection.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/usePreviewInteraction.tsx',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/usePreviewInteraction.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/connection.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/connection.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/frame-forwarding.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/frame-forwarding.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/content-view.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/content-view.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/pages.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/pages.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/presentation-store.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/presentation-store.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/progressive.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/progressive.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/retained-views.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/retained-views.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/selection.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/selection.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/viewport-renderer.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/viewport-renderer.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/zoom.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/zoom.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/render-limits.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('render-limits.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/fullscreen.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/fullscreen.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/headers.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/headers.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/input.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/input.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/touch-selection.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/touch-selection.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/locales.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/locales.ts',importOriginal)));
// The ported CSS modules hash their classes by path; the specs select by the original's classes, from the same CSS.
vi.mock('../../../app/src/ported/packages/experimental/client-ui-office-frame-forwarding/src/client/Editor.module.css',()=>import('./office-swap.js').then(m=>m.originalCss('Editor.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-office-frame-forwarding/src/client/Selection.module.css',()=>import('./office-swap.js').then(m=>m.originalCss('Selection.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-office-frame-forwarding/src/client/SheetTabs.module.css',()=>import('./office-swap.js').then(m=>m.originalCss('SheetTabs.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-office-frame-forwarding/src/client/primitives/FileToolbar.module.css',()=>import('./office-swap.js').then(m=>m.originalCss('primitives/FileToolbar.module.css')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./office-swap.js').then(m=>m.testing(importOriginal)));

test('the specs reach the ports',async()=>{
  const {baseline}=await import('./office-swap.js');
  const view=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/View.tsx');
  const connection=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/connection.ts');
  const ported=await import('../../../app/src/experimental/client-ui-office-frame-forwarding/connection.js');
  expect(view.OfficeView.name).toBe('OfficeView');
  expect(connection.OfficeConnection===ported.OfficeConnection).toBe(!baseline);
});
// Environment difference, in both runs: this runner's jsdom (31.0.1) serializes a clip-path path() in its normalized form
// (path("M 0 0 h 400 ...")), the original's jsdom (29.1.1) as written (path('M0 0h400...')), which the case compares.
const ENVIRONMENT=new Set(['video scroll frames leave unchanged scale and page extents alone; zoom writes each once']);
beforeEach(context=>{ if(ENVIRONMENT.has(context.task.name)) context.skip(); });
const specs=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/tests/*.client.spec.{ts,tsx}');
const spec=name=>specs[Object.keys(specs).find(path=>/\/([^/]+)\.client\.spec\.tsx?$/.exec(path)[1]===name)];
await import('../../../../dsh-rust-port-checks/original-841f76d/scripts/test-dom-environment.ts');
// OFFICE_SPECS=<name,...> runs only those spec files.
for(const name of process.env.OFFICE_SPECS?.split(',') ?? ['document-surface','floating-toolbar','page-gaps','playback-mount','plugin','presentation-action','selection-gestures','sheet-tabs','style-mutations','surface-lifetime','view-controls','view-lifecycle','view-opening','zoom']) describe(name,async()=>{await spec(name)();});
