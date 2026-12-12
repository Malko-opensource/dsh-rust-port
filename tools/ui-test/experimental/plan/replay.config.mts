// Replays the ORIGINAL ui-plan client specs (run in place from the original install) against the product port
// app/src/plan/. Modelled on tools/ui-test/experimental/session-controller/replay.config.mts.
// Usage, from the product root:
//   npx vitest run --config tools/ui-test/experimental/plan/replay.config.mts --maxWorkers=2
// Environment: as the original (node; plan-preview opts into jsdom itself).
// Included (3 files, 48 tests): browser-plugin (7), plan-resource (15), plan-preview (26).
// NOT redirected: the React components (PlanModeControl.tsx, PlanCard.tsx, PlanPreview.tsx), except for
// browser-plugin.client.spec.ts, which only checks the registered components' identity: there they resolve to the
// port's export-name modules (app/src/plan/PlanModeControl.js, PlanCard.js, PlanPreview.js). The 12 plan-preview cases
// that render PlanCards/PlanReviewOpen/PlanPreview/PlanTitle run the ORIGINAL components here and are replayed against
// the port through parity (tools/ui-test/experimental/plan-parity.test.js), as are all 7 cases of
// plan-mode-control.client.spec.tsx (not included here).
// Redirected (FILES): the plugin entry (port), the carried non-React modules (client-modules plan, plan-definition,
// plan-resource, review-preview, failure-line), the carried review store, dictionaries and node entry (app/src/ported).
// The ui-conversation event registry and Node assembler and the ui-sidebar-right controller, tab registry and store
// resolve to the product copies the product runs (client-modules).
// SINGLETONS: cordis and the client store are forced to the product copies. Set REPLAY_TRACE=1 to print each redirect.
import { ORIGINAL_ROOT, PORT_ROOT } from '../../../sibling-repos.mjs'
import { resolve } from 'node:path'
import { defineConfig } from 'vitest/config'
import { svelte } from '@sveltejs/vite-plugin-svelte'
import tsconfigPaths from '../../../../../dsh-rust-port-checks/original-841f76d/node_modules/vite-tsconfig-paths/dist/index.js'
import { standardDecoratorPlugin, vitestExecArgv } from '../../../../../dsh-rust-port-checks/original-841f76d/vitest.shared.ts'

const ORIG = ORIGINAL_ROOT
const PRODUCT = resolve(PORT_ROOT, 'app/src')
const PKG = 'packages/client/ui-plan/src/'
const CONV = 'packages/client/ui-conversation/src/client/'

// [original file, product file]
const CM = 'client-modules/packages/client/ui-plan/src/client/'
const SIDEBAR = 'packages/client/ui-sidebar-right/src/client/'
const FILES: [string, string][] = [
  [PKG + 'client/index.ts', 'plan/plugin.js'],
  [PKG + 'client/plan.ts', CM + 'plan.js'],
  [PKG + 'client/plan-definition.ts', CM + 'plan-definition.js'],
  [PKG + 'client/plan-resource.ts', CM + 'plan-resource.js'],
  [PKG + 'client/review-preview.ts', CM + 'review-preview.js'],
  [PKG + 'client/failure-line.ts', CM + 'failure-line.js'],
  [PKG + 'client/review-store.ts', 'ported/packages/client/ui-plan/src/client/review-store.ts'],
  [PKG + 'client/locales.ts', 'ported/packages/client/ui-plan/src/client/locales.ts'],
  [PKG + 'index.ts', 'ported/packages/client/ui-plan/src/index.ts'],
  [CONV + 'conversation/event-registry.ts', 'client-modules/packages/client/ui-conversation/src/client/conversation/event-registry.js'],
  [CONV + 'conversation/assembler.ts', 'client-modules/packages/client/ui-conversation/src/client/conversation/assembler.js'],
  [SIDEBAR + 'service.ts', 'client-modules/' + SIDEBAR + 'service.js'],
  [SIDEBAR + 'tab-registry.ts', 'client-modules/' + SIDEBAR + 'tab-registry.js'],
  [SIDEBAR + 'stores.ts', 'client-modules/' + SIDEBAR + 'stores.js'],
]
// [importer file name suffix, original file, product file]: identity-only redirects of React components.
const SPEC = 'ui-plan/tests/browser-plugin.client.spec.ts'
const BY_IMPORTER: [string, string, string][] = [
  [SPEC, PKG + 'client/PlanModeControl.tsx', 'plan/PlanModeControl.js'],
  [SPEC, PKG + 'client/PlanCard.tsx', 'plan/PlanCard.js'],
  [SPEC, PKG + 'client/PlanPreview.tsx', 'plan/PlanPreview.js'],
]
const SINGLETONS: [string, string][] = [
  ['vendor/cordis/src/index.ts', 'ported/vendor/cordis/src/index.js'],
  ['packages/client/store/src/index.ts', 'ported/packages/client/store/src/index.ts'],
]

function portOf(file: string, importer: string | undefined): string | undefined {
  for (const [suffix, from, to] of BY_IMPORTER) if (importer?.endsWith(suffix) && file === resolve(ORIG, from)) return resolve(PRODUCT, to)
  for (const [from, to] of [...SINGLETONS, ...FILES]) if (file === resolve(ORIG, from)) return resolve(PRODUCT, to)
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
        const port = portOf(resolved.id.split('?')[0], importer)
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
    include: [
      'packages/client/ui-plan/tests/browser-plugin.client.spec.ts',
      'packages/client/ui-plan/tests/plan-resource.client.spec.ts',
      'packages/client/ui-plan/tests/plan-preview.client.spec.tsx',
    ],
  },
})
