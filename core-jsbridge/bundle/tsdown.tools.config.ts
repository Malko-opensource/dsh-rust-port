// Bundles bundle/dsh-tools-entry.ts: the original's public tool-definition helpers (packages/core/tools/src/schema.ts:
// defineTool and its schema helpers) for local JavaScript plugins that import
// `@deepseek-ai/dsh-tools` without an installed build. Same options as the PTC bundle.
const defineConfig = (c: unknown) => c
const ORIGINAL = process.env.DSH_ORIGINAL!
export default defineConfig({
  cwd: ORIGINAL + '/packages/core/tools',
  entry: { 'sdk-cli-dsh-tools': process.env.DSH_TOOLS_ENTRY! },
  outDir: process.env.DSH_TOOLS_OUT!,
  format: ['esm'], platform: 'node', target: 'es2024', fixedExtension: false, dts: false, clean: false,
  noExternal: [/.*/],
  // Only HarnessError is taken from @deepseek-ai/dsh-llm (its re-export of
  // @deepseek-ai/dsh-error); the rest of the llm barrel needs the Typert
  // decorator build.
  plugins: [{
    name: 'dsh-llm-harness-error',
    resolveId: (id: string) => id === '@deepseek-ai/dsh-llm' ? ORIGINAL + '/packages/util/error/src/index.ts' : null,
  }],
  sourcemap: false,
})
