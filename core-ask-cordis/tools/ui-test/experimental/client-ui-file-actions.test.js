// Port check of ui-file-actions (the client plugin): the original package's specs run unchanged, each original module
// they reach replaced by its port (file-actions-swap.js).
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-file-actions.test.js
// Baseline (the original modules): FILE_ACTIONS_ORIGINAL=1 npx vitest run --config ... client-ui-file-actions.test.js
import {describe,expect,test,vi} from 'vitest';
vi.mock('@dsh-original/packages/client/ui-file-actions/src/client/index.ts',importOriginal=>import('./file-actions-swap.js').then(m=>m.swap('index.ts',importOriginal)));
vi.mock('@dsh-original/packages/client/ui-file-actions/src/client/context-menus.tsx',importOriginal=>import('./file-actions-swap.js').then(m=>m.swap('context-menus.tsx',importOriginal)));
vi.mock('@dsh-original/packages/client/ui-file-actions/src/client/files.ts',importOriginal=>import('./file-actions-swap.js').then(m=>m.swap('files.ts',importOriginal)));
vi.mock('@dsh-original/packages/client/ui-file-actions/src/client/locales.ts',importOriginal=>import('./file-actions-swap.js').then(m=>m.swap('locales.ts',importOriginal)));
const baseline=process.env.FILE_ACTIONS_ORIGINAL==='1';
test('the specs reach the ports',async()=>{
  const reach=async(path,key)=>(await import(/* @vite-ignore */ path))[key]===(await vi.importActual(/* @vite-ignore */ path))[key];
  expect(await reach('@dsh-original/packages/client/ui-file-actions/src/client/index.ts','apply')).toBe(baseline);
  expect(await reach('@dsh-original/packages/client/ui-file-actions/src/client/context-menus.tsx','registerFileMenus')).toBe(baseline);
  expect(await reach('@dsh-original/packages/client/ui-file-actions/src/client/files.ts','BrowserFileActions')).toBe(baseline);
});
const specs=import.meta.glob('@dsh-original/packages/client/ui-file-actions/tests/*.client.spec.{ts,tsx}');
for(const [path,load] of Object.entries(specs)) describe(path.split('/').pop(),async()=>{await load();});
