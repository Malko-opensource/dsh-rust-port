// Port check of ui-brand-official, the home frame layer (PixelWhale): the original spec runs unchanged, each original module it reaches replaced by its
// port (brand-swap.js). One spec per file: the frame spec replaces the renderer with a spy, the whale spec runs it.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-brand-official-frame.test.js
// Baseline (the original modules): BRAND_ORIGINAL=1 npx vitest run --config ... client-ui-brand-official-frame.test.js
import {describe,expect,test,vi} from 'vitest';
vi.mock('@dsh-original/packages/client/ui-brand-official/src/client/home-whale/PixelWhale.tsx',importOriginal=>import('./brand-swap.js').then(m=>m.swap('PixelWhale.tsx',importOriginal)));
vi.mock('../../../app/src/ported/packages/client/ui-brand-official/src/client/home-whale/renderer.ts',()=>import('./brand-swap.js').then(m=>m.spiedRenderer()));
vi.mock('../../../app/src/ported/packages/client/ui-brand-official/src/client/home-whale/PixelWhale.module.css',()=>import('./brand-swap.js').then(m=>m.originalCss('PixelWhale.module.css')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./open-in-app-swap.js').then(m=>m.testing(importOriginal)));
const baseline=process.env.BRAND_ORIGINAL==='1';
test('the spec reaches the port',async()=>{
  expect((await import('@dsh-original/packages/client/ui-brand-official/src/client/home-whale/PixelWhale.tsx')).PixelWhale===(await vi.importActual('@dsh-original/packages/client/ui-brand-official/src/client/home-whale/PixelWhale.tsx')).PixelWhale).toBe(baseline);
});
const specs=import.meta.glob('@dsh-original/packages/client/ui-brand-official/tests/pixel-whale.client.spec.tsx');
for(const [path,load] of Object.entries(specs)) describe(path.split('/').pop(),async()=>{await load();});
