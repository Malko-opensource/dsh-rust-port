// Replays the ORIGINAL ui-goal client specs (run in place from the original install) against the product port
// app/src/goal/. Modelled on tools/ui-test/experimental/session-controller/replay.config.mts.
// Usage, from the product root:
//   npx vitest run --config tools/ui-test/experimental/goal/replay.config.mts --maxWorkers=2
// Environment: as the original (node; browser-plugin and goal-command-input opt into jsdom themselves).
// Included (5 files, 37 tests): activation-source (5), user-text-rules (9), goal-command-input-styles (1),
// browser-plugin (15), goal-command-input (7).
// NOT redirected: the React components (GoalBar.tsx, GoalCommandInputView.tsx, GoalCommandReference.tsx). The redirect
// cannot swap a React component for a Svelte one, so the cases that render them run the ORIGINAL component here and
// are replayed against the port through parity (tools/ui-test/experimental/goal-parity.test.js): browser-plugin's
// 'GoalDock adapter' (2), goal-command-input's four render cases, and all 19 cases of goalbar.client.spec.tsx (not
// included here). goal-command-input-styles reads the CSS file next to the original source with readFileSync; the
// port imports the carried copy, which goal-parity.test.js checks byte-identical.
// Redirected (FILES): the plugin entry (port), the carried non-React modules (client-modules activation-source,
// goal-command-input, user-text-rules, slots), the carried dictionaries and node entry (app/src/ported). The
// ui-conversation UserText registry, whitespace rules and Node assembler resolve to the product copies, and the
// UiConversation that browser-plugin.client.spec.tsx constructs is the product's (composer/ui-conversation.js).
// SINGLETONS: cordis and the client store are forced to the product copies. Set REPLAY_TRACE=1 to print each redirect.
import { ORIGINAL_ROOT, PORT_ROOT } from '../../../sibling-repos.mjs'
import { resolve } from 'node:path'
import { defineConfig } from 'vitest/config'
import { svelte } from '@sveltejs/vite-plugin-svelte'
import tsconfigPaths from '../../../../../dsh-rust-port-checks/original-841f76d/node_modules/vite-tsconfig-paths/dist/index.js'
import { standardDecoratorPlugin, vitestExecArgv } from '../../../../../dsh-rust-port-checks/original-841f76d/vitest.shared.ts'

const ORIG = ORIGINAL_ROOT
const PRODUCT = resolve(PORT_ROOT, 'app/src')
const PKG = 'packages/client/ui-goal/src/'
const CONV = 'packages/client/ui-conversation/src/client/'

// [original file, product file]
const CM = 'client-modules/packages/client/ui-goal/src/client/'
const FILES: [string, string][] = [
  [PKG + 'client/index.ts', 'goal/plugin.js'],
  [PKG + 'client/activation-source.ts', CM + 'activation-source.js'],
  [PKG + 'client/goal-command-input.ts', CM + 'goal-command-input.js'],
  [PKG + 'client/user-text-rules.ts', CM + 'user-text-rules.js'],
  [PKG + 'client/slots.ts', CM + 'slots.js'],
  [PKG + 'client/locales.ts', 'ported/packages/client/ui-goal/src/client/locales.ts'],
  [PKG + 'index.ts', 'ported/packages/client/ui-goal/src/index.ts'],
  [CONV + 'conversation/user-text-registry.ts', 'client-modules/packages/client/ui-conversation/src/client/conversation/user-text-registry.js'],
  [CONV + 'user-text/whitespace-rules.ts', 'client-modules/packages/client/ui-conversation/src/client/user-text/whitespace-rules.js'],
  [CONV + 'conversation/assembler.ts', 'client-modules/packages/client/ui-conversation/src/client/conversation/assembler.js'],
]
// [importer file name suffix, original file, product file]: the spec's UiConversation is the product service.
const BY_IMPORTER: [string, string, string][] = [
  ['ui-goal/tests/browser-plugin.client.spec.tsx', CONV + 'index.ts', 'composer/ui-conversation.js'],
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
      'packages/client/ui-goal/tests/activation-source.client.spec.ts',
      'packages/client/ui-goal/tests/user-text-rules.client.spec.ts',
      'packages/client/ui-goal/tests/goal-command-input-styles.client.spec.ts',
      'packages/client/ui-goal/tests/browser-plugin.client.spec.tsx',
      'packages/client/ui-goal/tests/goal-command-input.client.spec.tsx',
    ],
  },
})
