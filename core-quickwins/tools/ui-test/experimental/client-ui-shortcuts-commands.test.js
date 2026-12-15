// Port check of ui-shortcuts plugin entry and commands: the original package's specs run unchanged, each original module they reach
// replaced by its port (shortcuts-swap.js), the ported CSS module mapped to the original stylesheet.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-shortcuts-commands.test.js
// Baseline (the original modules): SHORTCUTS_ORIGINAL=1 npx vitest run --config ... client-ui-shortcuts-commands.test.js
import {describe,expect,test,vi} from 'vitest';
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/src/client/Reference.tsx',importOriginal=>import('./shortcuts-swap.js').then(m=>m.swap('Reference.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/src/client/Editor.tsx',importOriginal=>import('./shortcuts-swap.js').then(m=>m.swap('Editor.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/src/client/Icons.tsx',importOriginal=>import('./shortcuts-swap.js').then(m=>m.swap('Icons.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/src/client/index.ts',importOriginal=>import('./shortcuts-swap.js').then(m=>m.swap('index.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/src/client/store.ts',importOriginal=>import('./shortcuts-swap.js').then(m=>m.swap('store.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/src/client/locales.ts',importOriginal=>import('./shortcuts-swap.js').then(m=>m.swap('locales.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/src/client/feedback.ts',importOriginal=>import('./shortcuts-swap.js').then(m=>m.swap('feedback.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/src/client/fixed.ts',importOriginal=>import('./shortcuts-swap.js').then(m=>m.swap('fixed.ts',importOriginal)));
// The entry registers the same bridged components the spec imports.
vi.mock('../../../app/src/experimental/ui-shortcuts/ShortcutReference.svelte',importOriginal=>import('./shortcuts-swap.js').then(m=>m.registered('ShortcutReference.svelte',importOriginal)));
vi.mock('../../../app/src/experimental/ui-shortcuts/ShortcutsRow.svelte',importOriginal=>import('./shortcuts-swap.js').then(m=>m.registered('ShortcutsRow.svelte',importOriginal)));
vi.mock('../../../app/src/ported/packages/client/ui-shortcuts/src/client/Reference.module.css',()=>import('./shortcuts-swap.js').then(m=>m.originalCss('Reference.module.css')));
vi.mock('../../../app/src/primitives/modal-layer.ts',importOriginal=>import('./shortcuts-swap.js').then(m=>m.modalLayer(importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./shortcuts-swap.js').then(m=>m.testing(importOriginal)));
const baseline=process.env.SHORTCUTS_ORIGINAL==='1';
test('the specs reach the ports',async()=>{
  expect((await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/src/client/index.ts')).apply===(await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/src/client/index.ts')).apply).toBe(baseline);
  expect((await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/src/client/Reference.tsx')).ShortcutReference===(await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/src/client/Reference.tsx')).ShortcutReference).toBe(baseline);
});
const specs=import.meta.glob([
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/tests/commands.client.spec.ts',
]);
for(const [path,load] of Object.entries(specs)) describe(path.split('/').pop(),async()=>{await load();});
