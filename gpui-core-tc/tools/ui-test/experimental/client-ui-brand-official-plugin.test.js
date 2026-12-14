// Port check of ui-brand-official, its plugin entry and sidebar brand: the original spec runs unchanged, each original module it reaches replaced by its
// port (brand-swap.js). One spec per file: the frame spec replaces the renderer with a spy, the whale spec runs it.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-brand-official-plugin.test.js
// Baseline (the original modules): BRAND_ORIGINAL=1 npx vitest run --config ... client-ui-brand-official-plugin.test.js
import {describe,expect,test,vi} from 'vitest';
vi.mock('@dsh-original/packages/client/ui-brand-official/src/client/index.ts',importOriginal=>import('./brand-swap.js').then(m=>m.swap('index.ts',importOriginal)));
vi.mock('@dsh-original/packages/client/ui-brand-official/src/client/Brand.tsx',importOriginal=>import('./brand-swap.js').then(m=>m.swap('Brand.tsx',importOriginal)));
vi.mock('@dsh-original/packages/client/ui-brand-official/src/client/home-whale/PixelWhale.tsx',importOriginal=>import('./brand-swap.js').then(m=>m.swap('PixelWhale.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./open-in-app-swap.js').then(m=>m.testing(importOriginal)));
const baseline=process.env.BRAND_ORIGINAL==='1';
test('the spec reaches the ports',async()=>{
  const reach=async(path,key)=>(await import(/* @vite-ignore */ path))[key]===(await vi.importActual(/* @vite-ignore */ path))[key];
  expect(await reach('@dsh-original/packages/client/ui-brand-official/src/client/index.ts','apply')).toBe(baseline);
  expect(await reach('@dsh-original/packages/client/ui-brand-official/src/client/Brand.tsx','OfficialBrandName')).toBe(baseline);
});
const specs=import.meta.glob('@dsh-original/packages/client/ui-brand-official/tests/browser-plugin.client.spec.tsx');
for(const [path,load] of Object.entries(specs)) describe(path.split('/').pop(),async()=>{await load();});
