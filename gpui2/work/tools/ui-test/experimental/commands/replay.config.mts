// Replays the ORIGINAL ui-commands client specs (run in place from the original install) against the product port
// app/src/commands/. Modelled on tools/ui-test/experimental/session-controller/replay.config.mts (read its header).
// Usage, from the product root:
//   npx vitest run --config tools/ui-test/experimental/commands/replay.config.mts --maxWorkers=2
// Specs: browser-plugin, directory, popup, service (node environment, as the original runs them: none opts into jsdom).
// popup-view.client.spec.tsx renders the React PopupSelectView with @testing-library/react; the redirect cannot swap a
// React component for a Svelte one, so its 27 cases are replayed through parity (tools/ui-test/experimental/
// commands-parity.test.js) instead and it is not included here.
// Code under test: every module the specs reach under the original's packages/client/ui-commands/src/client/** (and
// ui-input-trigger's src/client/**, src/core/**) resolves to the product port (first existing of the PORTS candidates;
// .js, then .ts, then .svelte). Type-only modules (contract.ts) fall back to the carried generated copies.
// ICON SWAP: service.client.spec.ts compares the built-in rows' glyph with IconGoalOutlineRegular imported from the
// original primitives barrel; the port's rows carry the product's Svelte port of that icon, so for that spec file
// alone the barrel import resolves to a module re-exporting the product icon (ported icons/index.ts). Nothing else of
// the barrel is used by that spec.
// SINGLETONS: only cordis and the client store are forced to ONE copy, the product's. Everything else the specs import
// (TestSessions, LocaleRuntime, SlotRegistry, vitest) is the original.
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
const PKG = 'packages/client/ui-commands/src/'
const CARRIED = 'client-modules/packages/client/ui-commands/src/'
const TRIGGER = 'packages/client/ui-input-trigger/src/'
const TRIGGER_CARRIED = 'client-modules/packages/client/ui-input-trigger/src/'
const SERVICE_SPEC = resolve(ORIG, 'packages/client/ui-commands/tests/service.client.spec.ts')
const ICON_SWAP = '\0product-icon-goal'

// [original source folder, product candidates (folder roots; tried in order with .js, .ts, .svelte)]
const PORTS: [string, string[]][] = [
  [PKG + 'client/', ['commands/', CARRIED + 'client/', 'ported/' + PKG + 'client/']],
  [PKG, ['ported/' + PKG, CARRIED]],
  [TRIGGER + 'client/', ['input-trigger/', TRIGGER_CARRIED + 'client/', 'ported/' + TRIGGER + 'client/']],
  [TRIGGER + 'core/', ['input-trigger/core/', TRIGGER_CARRIED + 'core/']],
  [TRIGGER, ['ported/' + TRIGGER, TRIGGER_CARRIED]],
]
// [original file, product file]
const SINGLETONS: [string, string][] = [
  ['vendor/cordis/src/index.ts', 'ported/vendor/cordis/src/index.js'],
  ['packages/client/store/src/index.ts', 'ported/packages/client/store/src/index.ts'],
]

const PACKAGE_ROOT = resolve(ORIG, 'packages/client/ui-commands/src/client') + sep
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
  cacheDir: resolve(PORT_ROOT, 'node_modules/.vite-replay-commands'),
  plugins: [
    {
      name: 'replay-against-product',
      enforce: 'pre',
      async resolveId(source, importer, options) {
        if (importer?.startsWith(PRODUCT)) return null
        if (importer === SERVICE_SPEC && source === '@deepseek-ai/dsh-client-ui-primitives/client') return ICON_SWAP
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
      load(id) {
        if (id !== ICON_SWAP) return null
        return `export { IconGoalOutlineRegular } from ${JSON.stringify(resolve(PRODUCT, 'ported/packages/client/ui-primitives/src/client/icons/index.ts'))}`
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
    include: ['packages/client/ui-commands/tests/*.client.spec.ts'],
  },
})
