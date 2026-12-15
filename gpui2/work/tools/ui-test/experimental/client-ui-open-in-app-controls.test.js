// Port check of ui-open-in-app opening controls and toast: the original package's specs run unchanged, each original module they reach
// replaced by its port (open-in-app-swap.js), the ported CSS module mapped to the original stylesheet.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-open-in-app-controls.test.js
// Baseline (the original modules): OPEN_IN_APP_ORIGINAL=1 npx vitest run --config ... client-ui-open-in-app-controls.test.js
import {describe,expect,test,vi} from 'vitest';
import {useOriginalDomEnvironment} from './dom-environment.js';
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
vi.mock('../../../app/src/ported/packages/client/ui-open-in-app/src/client/OpenTargetButton.module.css',()=>import('./open-in-app-swap.js').then(m=>m.originalCss('OpenTargetButton.module.css')));
vi.mock('../../../app/src/ported/packages/client/ui-primitives/src/client/focus.ts',importOriginal=>import('./open-in-app-swap.js').then(m=>m.focus(importOriginal)));
vi.mock('@dsh-original/packages/client/ui-primitives/src/client/focus.ts',importOriginal=>import('./open-in-app-swap.js').then(m=>m.deviceFocus(importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./open-in-app-swap.js').then(m=>m.testing(importOriginal)));
const baseline=process.env.OPEN_IN_APP_ORIGINAL==='1';
test('the specs reach the ports',async()=>{
  expect((await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/OpenTargetButton.tsx')).OpenTargetButton===(await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/OpenTargetButton.tsx')).OpenTargetButton).toBe(baseline);
  expect((await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/OpenInAppAction.tsx')).OpenInAppAction===(await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/OpenInAppAction.tsx')).OpenInAppAction).toBe(baseline);
  expect((await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/OpenPathAction.tsx')).OpenPathAction===(await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/OpenPathAction.tsx')).OpenPathAction).toBe(baseline);
  expect((await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/FileRouteAction.tsx')).FileRouteAction===(await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/FileRouteAction.tsx')).FileRouteAction).toBe(baseline);
  expect((await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/file-applications.ts')).useFileApplications===(await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/file-applications.ts')).useFileApplications).toBe(baseline);
  expect((await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/open-toast.tsx')).OpenInAppToast===(await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/open-toast.tsx')).OpenInAppToast).toBe(baseline);
});
useOriginalDomEnvironment();
const specs=import.meta.glob([
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/tests/file-applications.client.spec.tsx',
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/tests/file-route-action.client.spec.tsx',
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/tests/open-in-app-action.client.spec.tsx',
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/tests/open-path-action.client.spec.tsx',
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/tests/open-toast.client.spec.tsx',
]);
for(const [path,load] of Object.entries(specs)) describe(path.split('/').pop(),async()=>{await load();});
