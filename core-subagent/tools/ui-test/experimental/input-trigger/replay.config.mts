// Replays the ORIGINAL ui-input-trigger client specs (run in place from the original install) against the product port
// app/src/input-trigger/. Modelled on tools/ui-test/experimental/session-controller/replay.config.mts (read its header).
// Usage, from the product root:
//   npx vitest run --config tools/ui-test/experimental/input-trigger/replay.config.mts --maxWorkers=2
// Specs: apply, core-detect, core-menu, service (node environment, as the original runs them: none opts into jsdom).
// menu-view.client.spec.tsx renders the React MenuView with @testing-library/react; the redirect cannot swap a React
// component for a Svelte one, so its 24 cases are replayed through parity (tools/ui-test/experimental/
// input-trigger-parity.test.js) instead and it is not included here.
// Code under test: every module the specs reach under the original's packages/client/ui-input-trigger/src/client/**
// and src/core/** resolves to the product port (first existing of the PORTS candidates; .js, then .ts, then .svelte).
// Type-only modules (src/types.ts, client/contract.ts, client/slots.ts, core/contract.ts) fall back to the carried
// generated copies (client-modules, `export {}`), the node half src/index.ts to the carried TS.
// SINGLETONS: only cordis and the client store are forced to ONE copy, the product's. Everything else the specs import
// (LocaleRuntime, SlotRegistry, createScope/scopeOf, vitest) is the original.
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
const PKG = 'packages/client/ui-input-trigger/src/'
const CARRIED = 'client-modules/packages/client/ui-input-trigger/src/'

// [original source folder, product candidates (folder roots; tried in order with .js, .ts, .svelte)]
const PORTS: [string, string[]][] = [
  [PKG + 'client/', ['input-trigger/', CARRIED + 'client/', 'ported/' + PKG + 'client/']],
  [PKG + 'core/', ['input-trigger/core/', CARRIED + 'core/']],
  [PKG, ['ported/' + PKG, CARRIED]],
]
// [original file, product file]
const SINGLETONS: [string, string][] = [
  ['vendor/cordis/src/index.ts', 'ported/vendor/cordis/src/index.js'],
  ['packages/client/store/src/index.ts', 'ported/packages/client/store/src/index.ts'],
]

const PACKAGE_SRC = resolve(ORIG, 'packages/client/ui-input-trigger/src') + sep
const LOCALE_MODULE = /[\\/]locales\.ts$/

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
  cacheDir: resolve(PORT_ROOT, 'node_modules/.vite-replay-input-trigger'),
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
        // import their own dictionaries, and imports from the product are not redirected): keep them pinned, so a
        // changed product translation fails the assertion instead of moving both sides. The importer is not a usable
        // test: Vitest resolves some spec imports with the root index.html as importer.
        if (LOCALE_MODULE.test(file) && file.startsWith(PACKAGE_SRC)) return null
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
    include: ['packages/client/ui-input-trigger/tests/*.client.spec.ts'],
  },
})
