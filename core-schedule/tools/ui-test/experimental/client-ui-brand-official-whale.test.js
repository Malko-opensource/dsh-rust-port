// Port check of ui-brand-official, the home whale renderer: the original spec runs unchanged, each original module it reaches replaced by its
// port (brand-swap.js). One spec per file: the frame spec replaces the renderer with a spy, the whale spec runs it.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-brand-official-whale.test.js
// Baseline (the original modules): BRAND_ORIGINAL=1 npx vitest run --config ... client-ui-brand-official-whale.test.js
import {describe,expect,test,vi} from 'vitest';
vi.mock('@dsh-original/packages/client/ui-brand-official/src/client/home-whale/renderer.ts',importOriginal=>import('./brand-swap.js').then(m=>m.swap('renderer.ts',importOriginal)));
vi.mock('@dsh-original/packages/client/ui-brand-official/src/client/home-whale/code-fill.ts',importOriginal=>import('./brand-swap.js').then(m=>m.swap('code-fill.ts',importOriginal)));
vi.mock('@dsh-original/packages/client/ui-brand-official/src/client/home-whale/artwork.ts',importOriginal=>import('./brand-swap.js').then(m=>m.swap('artwork.ts',importOriginal)));
const baseline=process.env.BRAND_ORIGINAL==='1';
test('the spec reaches the port',async()=>{
  expect((await import('@dsh-original/packages/client/ui-brand-official/src/client/home-whale/renderer.ts')).attachPixelWhale===(await vi.importActual('@dsh-original/packages/client/ui-brand-official/src/client/home-whale/renderer.ts')).attachPixelWhale).toBe(baseline);
});
const specs=import.meta.glob('@dsh-original/packages/client/ui-brand-official/tests/home-whale.client.spec.tsx');
for(const [path,load] of Object.entries(specs)) describe(path.split('/').pop(),async()=>{await load();});
