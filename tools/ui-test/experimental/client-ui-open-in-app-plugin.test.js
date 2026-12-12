// Port check of ui-open-in-app plugin entry: the original package's specs run unchanged, each original module they reach
// replaced by its port (open-in-app-swap.js), the ported CSS module mapped to the original stylesheet.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-open-in-app-plugin.test.js
// Baseline (the original modules): OPEN_IN_APP_ORIGINAL=1 npx vitest run --config ... client-ui-open-in-app-plugin.test.js
import {describe,expect,test,vi} from 'vitest';
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/OpenTargetButton.tsx',importOriginal=>import('./open-in-app-swap.js').then(m=>m.swap('OpenTargetButton.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/OpenInAppAction.tsx',importOriginal=>import('./open-in-app-swap.js').then(m=>m.swap('OpenInAppAction.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/OpenPathAction.tsx',importOriginal=>import('./open-in-app-swap.js').then(m=>m.swap('OpenPathAction.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/OpenPathEmptyAction.tsx',importOriginal=>import('./open-in-app-swap.js').then(m=>m.swap('OpenPathEmptyAction.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/FileRouteAction.tsx',importOriginal=>import('./open-in-app-swap.js').then(m=>m.swap('FileRouteAction.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/file-applications.ts',importOriginal=>import('./open-in-app-swap.js').then(m=>m.swap('file-applications.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/open-toast.tsx',importOriginal=>import('./open-in-app-swap.js').then(m=>m.swap('open-toast.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/context-menus.tsx',importOriginal=>import('./open-in-app-swap.js').then(m=>m.swap('context-menus.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/index.ts',importOriginal=>import('./open-in-app-swap.js').then(m=>m.swap('index.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/controller.ts',importOriginal=>import('./open-in-app-swap.js').then(m=>m.swap('controller.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/open-path.ts',importOriginal=>import('./open-in-app-swap.js').then(m=>m.swap('open-path.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/session-open-with.ts',importOriginal=>import('./open-in-app-swap.js').then(m=>m.swap('session-open-with.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/outcome.ts',importOriginal=>import('./open-in-app-swap.js').then(m=>m.swap('outcome.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/applications.ts',importOriginal=>import('./open-in-app-swap.js').then(m=>m.swap('applications.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/locales.ts',importOriginal=>import('./open-in-app-swap.js').then(m=>m.swap('locales.ts',importOriginal)));
// The entry registers the same bridged components the spec imports and compares with.
vi.mock('../../../app/src/experimental/ui-open-in-app/OpenInAppToast.svelte',importOriginal=>import('./open-in-app-swap.js').then(m=>m.registered('OpenInAppToast.svelte',importOriginal)));
vi.mock('../../../app/src/experimental/ui-open-in-app/OpenInAppAction.svelte',importOriginal=>import('./open-in-app-swap.js').then(m=>m.registered('OpenInAppAction.svelte',importOriginal)));
vi.mock('../../../app/src/experimental/ui-open-in-app/OpenPathAction.svelte',importOriginal=>import('./open-in-app-swap.js').then(m=>m.registered('OpenPathAction.svelte',importOriginal)));
vi.mock('../../../app/src/experimental/ui-open-in-app/OpenPathEmptyAction.svelte',importOriginal=>import('./open-in-app-swap.js').then(m=>m.registered('OpenPathEmptyAction.svelte',importOriginal)));
vi.mock('../../../app/src/experimental/ui-open-in-app/FileRouteAction.svelte',importOriginal=>import('./open-in-app-swap.js').then(m=>m.registered('FileRouteAction.svelte',importOriginal)));
vi.mock('../../../app/src/experimental/ui-open-in-app/ContextMenuApplicationIcon.svelte',importOriginal=>import('./open-in-app-swap.js').then(m=>m.registered('ContextMenuApplicationIcon.svelte',importOriginal)));
vi.mock('../../../app/src/ported/packages/client/ui-open-in-app/src/client/OpenTargetButton.module.css',()=>import('./open-in-app-swap.js').then(m=>m.originalCss('OpenTargetButton.module.css')));
vi.mock('../../../app/src/ported/packages/client/ui-primitives/src/client/focus.ts',importOriginal=>import('./open-in-app-swap.js').then(m=>m.focus(importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./open-in-app-swap.js').then(m=>m.testing(importOriginal)));
const baseline=process.env.OPEN_IN_APP_ORIGINAL==='1';
test('the specs reach the ports',async()=>{
  expect((await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/index.ts')).apply===(await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/index.ts')).apply).toBe(baseline);
  expect((await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/open-toast.tsx')).OpenInAppToast===(await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/open-toast.tsx')).OpenInAppToast).toBe(baseline);
});
const specs=import.meta.glob([
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/tests/browser-plugin.client.spec.ts',
]);
for(const [path,load] of Object.entries(specs)) describe(path.split('/').pop(),async()=>{await load();});
