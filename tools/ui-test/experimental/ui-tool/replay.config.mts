// Replays the ORIGINAL ui-tool client specs (run in place from the original install) against the product port.
// Usage, from the product root:
//   npx vitest run --config tools/ui-test/experimental/ui-tool/replay.config.mts --maxWorkers=2 [spec name filter]
// Each spec keeps the environment it declares (`// @vitest-environment jsdom` at the top of most files; node otherwise,
// as the original vitest.config.ts runs client specs).
// Code under test: every non-React module the specs reach under packages/client/ui-tool/src/client/** (the models,
// file-menu, contract/slots, locale, toolviews/plan-summary) resolves to the product copy (app/src/client-modules/...
// generated JS, else app/src/ported/... TS). React modules (.tsx) and the React-composing apply.ts/index.ts stay the
// original: the redirect cannot swap a React component for a Svelte one, so their rendering cases run the ORIGINAL
// React components over the PRODUCT models; the Svelte components are covered by the parity tests
// (tools/ui-test/experimental/ui-tool-*.test.js).
// SINGLETONS: cordis and the client store are forced to ONE copy, the product's, so original test support and the port
// share one cordis Context and one store (as in session-controller/replay.config.mts).
// Set REPLAY_TRACE=1 to print each redirect. To extend, ADD lines to PORTS/SINGLETONS only.
import { ORIGINAL_ROOT, PORT_ROOT } from '../../../sibling-repos.mjs'
import { existsSync } from 'node:fs'
import { resolve, sep } from 'node:path'
import { defineConfig } from 'vitest/config'
import tsconfigPaths from '../../../../../dsh-rust-port-checks/original-841f76d/node_modules/vite-tsconfig-paths/dist/index.js'
import { standardDecoratorPlugin, vitestExecArgv } from '../../../../../dsh-rust-port-checks/original-841f76d/vitest.shared.ts'

const ORIG = ORIGINAL_ROOT
const PRODUCT = resolve(PORT_ROOT, 'app/src')

// [original source folder, product candidates (folder roots; tried in order with .js then .ts)]
const PORTS: [string, string[]][] = [
  ['packages/client/ui-tool/src/client/', [
    'client-modules/packages/client/ui-tool/src/client/',
    'ported/packages/client/ui-tool/src/client/',
  ]],
]
// Original files under a PORTS folder that stay the original (React composition).
const KEEP = new Set([
  'packages/client/ui-tool/src/client/apply.ts',
  'packages/client/ui-tool/src/client/index.ts',
].map(file => resolve(ORIG, file)))
// [original file, product file]
const SINGLETONS: [string, string][] = [
  ['vendor/cordis/src/index.ts', 'ported/vendor/cordis/src/index.js'],
  ['packages/client/store/src/index.ts', 'ported/packages/client/store/src/index.ts'],
]

const PACKAGE_SRC = resolve(ORIG, 'packages/client/ui-tool/src') + sep
const LOCALE_MODULE = /[\\/]locales\.ts$/

function portOf(file: string): string | undefined {
  for (const [from, to] of SINGLETONS) if (file === resolve(ORIG, from)) return resolve(PRODUCT, to)
  if (file.endsWith('.tsx') || file.endsWith('.css') || KEEP.has(file)) return undefined
  for (const [folder, candidates] of PORTS) {
    const base = resolve(ORIG, folder) + sep
    if (!file.startsWith(base)) continue
    const rel = file.slice(base.length).replace(/\.ts$/, '')
    for (const candidate of candidates) {
      for (const ext of ['.js', '.ts']) {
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
    standardDecoratorPlugin(),
    tsconfigPaths({ root: ORIG, projects: [resolve(ORIG, 'tsconfig.base.json')] }),
  ],
  test: {
    root: ORIG,
    environment: 'node',
    execArgv: vitestExecArgv,
    include: ['packages/client/ui-tool/tests/*.client.spec.{ts,tsx}'],
  },
})
