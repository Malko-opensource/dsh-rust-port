// Replays the ORIGINAL ui-workflow-run client specs (run in place from the original install) against the product port
// app/src/workflow-run/. Modelled on tools/ui-test/experimental/session-controller/replay.config.mts.
// Usage, from the product root:
//   npx vitest run --config tools/ui-test/experimental/workflow-run/replay.config.mts --maxWorkers=2
// Environment: as the original (node; workflow-run.client.spec.tsx opts into jsdom itself).
// Redirected (FILES): the plugin entry (src/client/index.ts -> plugin.js), the Definition and the dictionaries.
// NOT redirected: src/client/WorkflowRunPanel.tsx. The redirect cannot swap the React component for the Svelte port, so
// the spec's 'WorkflowRunPanel' describe block (26 cases) renders the ORIGINAL component here; those cases are replayed
// against the port through parity (tools/ui-test/experimental/workflow-run-parity.test.js). The 'workflow-run
// Conversation Definition' (9) and 'plugin lifecycle' (2) cases run on the port.
// panel-styles.client.spec.ts reads the CSS file next to the original source with readFileSync (no module import to
// redirect); the port imports the carried copy app/src/ported/packages/client/ui-workflow-run/src/client/
// WorkflowRunPanel.module.css, which workflow-run-parity.test.js checks byte-identical to the original.
// SINGLETONS: cordis and the client store are forced to the product copies, as in the session-controller replay.
// Set REPLAY_TRACE=1 to print each redirect.
import { ORIGINAL_ROOT, PORT_ROOT } from '../../../sibling-repos.mjs'
import { resolve } from 'node:path'
import { defineConfig } from 'vitest/config'
import { svelte } from '@sveltejs/vite-plugin-svelte'
import tsconfigPaths from '../../../../../dsh-rust-port-checks/original-841f76d/node_modules/vite-tsconfig-paths/dist/index.js'
import { standardDecoratorPlugin, vitestExecArgv } from '../../../../../dsh-rust-port-checks/original-841f76d/vitest.shared.ts'

const ORIG = ORIGINAL_ROOT
const PRODUCT = resolve(PORT_ROOT, 'app/src')
const PKG = 'packages/client/ui-workflow-run/src/'

// [original file, product file]
const FILES: [string, string][] = [
  [PKG + 'client/index.ts', 'workflow-run/plugin.js'],
  [PKG + 'client/workflow-definition.ts', 'workflow-run/workflow-definition.js'],
  [PKG + 'client/locales.ts', 'ported/packages/client/ui-workflow-run/src/client/locales.ts'],
  [PKG + 'index.ts', 'ported/packages/client/ui-workflow-run/src/index.ts'],
]
const SINGLETONS: [string, string][] = [
  ['vendor/cordis/src/index.ts', 'ported/vendor/cordis/src/index.js'],
  ['packages/client/store/src/index.ts', 'ported/packages/client/store/src/index.ts'],
]

function portOf(file: string): string | undefined {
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
        const port = portOf(resolved.id.split('?')[0])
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
    include: ['packages/client/ui-workflow-run/tests/*.client.spec.{ts,tsx}'],
  },
})
