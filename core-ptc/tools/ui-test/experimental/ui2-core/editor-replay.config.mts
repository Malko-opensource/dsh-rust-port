// Replays the ORIGINAL ui-conversation composer editor specs (run in place from the original install, with the
// original's own test plugins, aliases and DOM setup) against the product's port of the input shell and its Lexical
// editor (app/src/composer/input/: facade.js, file-intake.js, editor/*). The specs' React InputBar stays the original,
// but its editor surface is the product's: DraftEditorIsland.tsx mounts DraftEditor.svelte (ComposerContentEditable,
// DecoratorPortals and the chip faces) inside it, and DecoratorPortalsShim.tsx serves any other React decorator loop.
// Usage, from the product root:
//   npx vitest run --config tools/ui-test/experimental/ui2-core/editor-replay.config.mts
// SINGLETONS: `lexical` and `@lexical/*` resolve as the original checkout resolves them (one Lexical for the specs, the
// product port and @lexical/headless, which the product does not install); cordis and the client store are the product's.
// Set REPLAY_TRACE=1 to print each redirect.
import { ORIGINAL_ROOT, PORT_ROOT } from '../../../sibling-repos.mjs'
import { resolve } from 'node:path'
import { defineConfig } from 'vitest/config'
import { svelte } from '@sveltejs/vite-plugin-svelte'
import original from '../../../../../dsh-rust-port-checks/original-841f76d/vitest.config.ts'

const ORIG = process.env.DSH_ORIGINAL_ROOT ?? ORIGINAL_ROOT
const PRODUCT = resolve(PORT_ROOT, 'app/src') + '/'
const SRC = resolve(ORIG, 'packages/client/ui-conversation/src/client') + '/'
const CARRIED = PRODUCT + 'client-modules/packages/client/ui-conversation/src/client/'
const PORT = PRODUCT + 'composer/input/'
const ANCHOR = resolve(ORIG, 'packages/client/ui-conversation/src/client/index.ts')
const EDITOR = ['runtime', 'projection', 'span-map', 'keymap', 'command-chip-selection', 'reference-activation', 'view-binding',
  'chip-node', 'command-chip-node', 'QuoteNode']
const PORTS: Record<string, string> = {
  'input/facade.ts': PORT + 'facade.js',
  'input/file-intake.ts': PORT + 'file-intake.js',
  'input/editor/DecoratorPortals.tsx': resolve(import.meta.dirname, 'DecoratorPortalsShim.tsx'),
  // The editor views are the product's Svelte ones (DraftEditor.svelte with ComposerContentEditable.svelte,
  // DecoratorPortals.svelte and the chip faces), mounted as an island in the original React InputBar.
  'input/editor/DraftEditor.tsx': resolve(import.meta.dirname, 'DraftEditorIsland.tsx'),
  'input/editor/text-ref.ts': CARRIED + 'input/editor/text-ref.js',
  'input/machine.ts': CARRIED + 'input/machine.js',
  'input/prompt.ts': CARRIED + 'input/prompt.js',
  'input/submission-policy.ts': CARRIED + 'input/submission-policy.js',
  'input/decorations.ts': PRODUCT + 'ported/packages/client/ui-conversation/src/client/input/decorations.ts',
  'draft.ts': CARRIED + 'draft.js',
}
for (const name of EDITOR) {
  PORTS[`input/editor/${name}.ts`] = PORT + `editor/${name}.js`
  PORTS[`input/editor/${name}.tsx`] = PORT + `editor/${name}.js`
}
const SINGLETONS: Record<string, string> = {
  '@deepseek-ai/cordis': PRODUCT + 'ported/vendor/cordis/src/index.js',
  '@deepseek-ai/dsh-client-store': PRODUCT + 'ported/packages/client/store/src/index.ts',
}


export default defineConfig({
  root: ORIG,
  cacheDir: resolve(PORT_ROOT, 'node_modules/.vite-replay-ui2-editor'),
  plugins: [
    {
      name: 'replay-against-product',
      enforce: 'pre',
      async resolveId(source, importer, options) {
        if (source === 'lexical' || source.startsWith('@lexical/') || ((source === 'react' || source.startsWith('react/') || source === 'react-dom')
          && (importer?.includes('DecoratorPortalsShim') || importer?.includes('DraftEditorIsland')))) {
          if (importer?.startsWith(ORIG + '/')) return null
          return (await this.resolve(source, ANCHOR, { ...options, skipSelf: true }))?.id ?? null
        }
        if (SINGLETONS[source] && !importer?.startsWith(PRODUCT)) return SINGLETONS[source]
        if (importer?.startsWith(PRODUCT) || importer?.includes('/experimental/ui2-core/')) return null
        const resolved = await this.resolve(source, importer, { ...options, skipSelf: true })
        if (!resolved) return null
        const file = resolved.id.split('?')[0]
        if (!file.startsWith(SRC)) return null
        const port = PORTS[file.slice(SRC.length)]
        if (port !== undefined && process.env.REPLAY_TRACE) console.error('replay:', file, '->', port)
        return port ?? null
      },
    },
    svelte(),
    ...original.plugins,
  ],
  // Svelte's client runtime for the mounted faces (as the product's UI tests resolve it).
  resolve: {...original.resolve, conditions: ['browser']},
  test: {
    root: ORIG,
    execArgv: original.test.projects?.[0]?.test?.execArgv,
    setupFiles: original.test.setupFiles,
    include: ['packages/client/ui-conversation/tests/{input-matrix,input-scenarios}.client.spec.tsx',
      'packages/client/ui-conversation/tests/{reference-insertion,reference-activation,composer-history,draft-document}.client.spec.ts',
      'packages/client/ui-conversation/tests/lexical-editor-core.client.spec.tsx'],
    server: {deps: {inline: [/\/app\/src\//]}},
  },
})
