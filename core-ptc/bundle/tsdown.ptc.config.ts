// Bundles the original Node PTC child (packages/ptc-runtime/ptc-runtime-node/src/process-entry.ts)
// exactly as the original's tsdown.config.ts does for lib/process.js, but from source.
const defineConfig = (c: unknown) => c
const ORIGINAL = process.env.DSH_ORIGINAL!
export default defineConfig({
  cwd: ORIGINAL + '/packages/ptc-runtime/ptc-runtime-node',
  entry: { process: ORIGINAL + '/packages/ptc-runtime/ptc-runtime-node/src/process-entry.ts' },
  outDir: process.env.DSH_PTC_OUT!,
  format: ['esm'], platform: 'node', target: 'es2024', fixedExtension: false, dts: false, clean: false,
  noExternal: [/.*/],
  sourcemap: false,
})
