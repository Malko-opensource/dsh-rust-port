// Replays the ORIGINAL ui-model-selection client specs (run in place from the original install) against the product
// port app/src/model-selection/. Modelled on tools/ui-test/experimental/commands/replay.config.mts (read its header).
// Usage, from the product root:
//   npx vitest run --config tools/ui-test/experimental/model-selection/replay.config.mts --maxWorkers=2
// Specs: browser-plugin, catalog (node environment, as the original runs them). model-select.client.spec.tsx and
// model-menu-pane.client.spec.tsx render the React ModelSelect with @testing-library/react; the redirect cannot swap a
// React component for a Svelte one, so their cases are replayed through parity
// (tools/ui-test/experimental/model-selection-parity.test.js) instead and they are not included here.
// Code under test: every module the specs reach under the original's packages/client/ui-model-selection/src/client/**
// resolves to the product port (first existing of the PORTS candidates; .js, then .ts, then .svelte). Type-only
// modules (slots.ts) fall back to the carried generated copies. The entry imports the Svelte seat (ModelSelect.svelte),
// compiled by the svelte plugin; the specs only read its registration.
// SINGLETONS: only cordis and the client store are forced to ONE copy, the product's. Everything else the specs import
// (TestRemote, LocaleRuntime, createScope, ProjectionValueStore, vitest) is the original.
// Set REPLAY_TRACE=1 to print each redirect.
import { ORIGINAL_ROOT, PORT_ROOT } from '../../../sibling-repos.mjs'
import { existsSync } from 'node:fs'
import { resolve, sep } from 'node:path'
import { defineConfig } from 'vitest/config'
import { svelte } from '@sveltejs/vite-plugin-svelte'
import tsconfigPaths from '../../../../../dsh-rust-port-checks/original-841f76d/node_modules/vite-tsconfig-paths/dist/index.js'
import { standardDecoratorPlugin, vitestExecArgv } from '../../../../../dsh-rust-port-checks/original-841f76d/vitest.shared.ts'

const ORIG = ORIGINAL_ROOT
const PRODUCT = resolve(PORT_ROOT, 'app/src')
const PKG = 'packages/client/ui-model-selection/src/'
const CARRIED = 'client-modules/packages/client/ui-model-selection/src/'

// [original source folder, product candidates (folder roots; tried in order with .js, .ts, .svelte)]
const PORTS: [string, string[]][] = [
  [PKG + 'client/', ['model-selection/', CARRIED + 'client/', 'ported/' + PKG + 'client/']],
  [PKG, ['ported/' + PKG, CARRIED]],
]
// [original file, product file]
const SINGLETONS: [string, string][] = [
  ['vendor/cordis/src/index.ts', 'ported/vendor/cordis/src/index.js'],
  ['packages/client/store/src/index.ts', 'ported/packages/client/store/src/index.ts'],
]

const PACKAGE_ROOT = resolve(ORIG, 'packages/client/ui-model-selection/src/client') + sep
const LOCALE_MODULE = /[\\/]src[\\/]client[\\/]locales\.ts$/

function portOf(file: string): string | undefined {
  for (const [from, to] of SINGLETONS) if (file === resolve(ORIG, from)) return resolve(PRODUCT, to)
  for (const [folder, candidates] of PORTS) {
    const base = resolve(ORIG, folder) + sep
    if (!file.startsWith(base)) continue
    const rel = file.slice(base.length).replace(/\.tsx?$/, '')
    for (const candidate of candidates) {
      for (const ext of ['.js', '.ts', '.svelte']) {
        const target = resolve(PRODUCT, candidate, rel + ext)
        if (existsSync(target)) return target
      }
    }
    throw new Error(`replay: no product port for ${folder}${rel}`)
  }
  return undefined
}

export default defineConfig({
  root: ORIG,
  // Own optimizer cache: other agents replay from the same original root at the same time.
  cacheDir: resolve(PORT_ROOT, 'node_modules/.vite-replay-model-selection'),
  plugins: [
    {
      name: 'replay-against-product',
      enforce: 'pre',
      async resolveId(source, importer, options) {
        if (importer?.startsWith(PRODUCT)) return null
        const resolved = await this.resolve(source, importer, { ...options, skipSelf: true })
        if (!resolved) return null
        const file = resolved.id.split('?')[0]
        // The package's dictionaries reached from the original side are the specs' expected text (the product modules
        // import their own locales.js, and imports from the product are not redirected): keep them pinned, so a changed
        // product translation fails the assertion instead of moving both sides. The importer is not a usable test here:
        // Vitest resolves some spec imports with the root index.html as importer.
        if (LOCALE_MODULE.test(file) && file.startsWith(PACKAGE_ROOT)) return null
        const port = portOf(file)
        if (port !== undefined && process.env.REPLAY_TRACE) console.error('replay:', resolved.id, '->', port)
        return port === undefined ? null : port
      },
    },
    svelte(),
    standardDecoratorPlugin(),
    tsconfigPaths({ root: ORIG, projects: [resolve(ORIG, 'tsconfig.base.json')] }),
  ],
  test: {
    root: ORIG,
    environment: 'node',
    execArgv: vitestExecArgv,
    include: ['packages/client/ui-model-selection/tests/*.client.spec.ts'],
  },
})
