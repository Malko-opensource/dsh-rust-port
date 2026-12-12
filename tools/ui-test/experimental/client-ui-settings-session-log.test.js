// Port check of ui-settings-session-log: the original package's specs run unchanged, each original module they reach
// replaced by its port (session-log-swap.js), the ported CSS module mapped to the original stylesheet.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-settings-session-log.test.js
// Baseline (the original modules): SESSION_LOG_ORIGINAL=1 npx vitest run --config ... client-ui-settings-session-log.test.js
import {describe,expect,test,vi} from 'vitest';
vi.mock('@dsh-original/packages/client/ui-settings-session-log/src/client/UploadRow.tsx',importOriginal=>import('./session-log-swap.js').then(m=>m.swap('UploadRow.tsx',importOriginal)));
vi.mock('@dsh-original/packages/client/ui-settings-session-log/src/client/index.ts',importOriginal=>import('./session-log-swap.js').then(m=>m.swap('index.ts',importOriginal)));
vi.mock('@dsh-original/packages/client/ui-settings-session-log/src/client/upload-preference.ts',importOriginal=>import('./session-log-swap.js').then(m=>m.swap('upload-preference.ts',importOriginal)));
vi.mock('@dsh-original/packages/client/ui-settings-session-log/src/client/locales.ts',importOriginal=>import('./session-log-swap.js').then(m=>m.swap('locales.ts',importOriginal)));
vi.mock('../../../app/src/ported/packages/client/ui-settings-session-log/src/client/UploadRow.module.css',()=>import('./session-log-swap.js').then(m=>m.originalCss('UploadRow.module.css')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./session-log-swap.js').then(m=>m.testing(importOriginal)));
const baseline=process.env.SESSION_LOG_ORIGINAL==='1';
test('the specs reach the ports',async()=>{
  const reach=async(path,key)=>(await import(/* @vite-ignore */ path))[key]===(await vi.importActual(/* @vite-ignore */ path))[key];
  expect(await reach('@dsh-original/packages/client/ui-settings-session-log/src/client/index.ts','apply')).toBe(baseline);
  expect(await reach('@dsh-original/packages/client/ui-settings-session-log/src/client/UploadRow.tsx','UploadRow')).toBe(baseline);
  expect(await reach('@dsh-original/packages/client/ui-settings-session-log/src/client/upload-preference.ts','UploadPreference')).toBe(baseline);
});
// upload.client.spec.tsx compares the Chinese row with toMatchFileSnapshot('./expected/upload-row.zh.txt'), which resolves
// against this file: expected/upload-row.zh.txt here is a copy of the original's, and must stay byte-identical to it.
test('the row snapshot the spec compares with is the original expectation',async()=>{
  const [copy]=Object.values(import.meta.glob('./expected/upload-row.zh.txt',{query:'?raw',import:'default'}));
  const [original]=Object.values(import.meta.glob('@dsh-original/packages/client/ui-settings-session-log/tests/expected/upload-row.zh.txt',{query:'?raw',import:'default'}));
  expect(await copy()).toBe(await original());
});
const specs=import.meta.glob('@dsh-original/packages/client/ui-settings-session-log/tests/*.client.spec.{ts,tsx}');
for(const [path,load] of Object.entries(specs)) describe(path.split('/').pop(),async()=>{await load();});
