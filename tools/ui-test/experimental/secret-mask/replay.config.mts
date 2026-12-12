// Replays the ORIGINAL ui-secret-mask client specs (run in place from the original install) against the product port
// app/src/secret-mask/. Modelled on tools/ui-test/experimental/session-controller/replay.config.mts.
// Usage, from the product root:
//   npx vitest run --config tools/ui-test/experimental/secret-mask/replay.config.mts --maxWorkers=2
// Environment: as the original (node; no spec here opts into jsdom).
// Included: browser-plugin, secret-rule, secret-rule-equivalence (55 tests, equal to the original's own counts).
// NOT included: secret-text.client.spec.tsx renders the React SecretText with @testing-library/react; the redirect
// cannot swap a React component for a Svelte one, so its 3 cases are replayed through parity
// (tools/ui-test/experimental/secret-mask-parity.test.js).
// Redirected (FILES): the plugin entry, the rule and the scanner (port), the carried formats/masks/tables and node entry
// (app/src/ported, byte-identical to the original) and the carried dictionaries (client-modules locales.js). The
// ui-conversation UserText registry, its whitespace rules and UiConversation itself resolve to the product copies the
// product runs (client-modules registry and rules, composer/ui-conversation.js). SecretText.tsx resolves to the Svelte
// port only for browser-plugin.client.spec.ts, which checks the registered component's identity and renders nothing.
// SINGLETONS: cordis and the client store are forced to the product copies. Set REPLAY_TRACE=1 to print each redirect.
import { ORIGINAL_ROOT, PORT_ROOT } from '../../../sibling-repos.mjs'
import { resolve } from 'node:path'
import { defineConfig } from 'vitest/config'
import { svelte } from '@sveltejs/vite-plugin-svelte'
import tsconfigPaths from '../../../../../dsh-rust-port-checks/original-841f76d/node_modules/vite-tsconfig-paths/dist/index.js'
import { standardDecoratorPlugin, vitestExecArgv } from '../../../../../dsh-rust-port-checks/original-841f76d/vitest.shared.ts'

const ORIG = ORIGINAL_ROOT
const PRODUCT = resolve(PORT_ROOT, 'app/src')
const PKG = 'packages/client/ui-secret-mask/src/'
const CONV = 'packages/client/ui-conversation/src/client/'

// [original file, product file]
const FILES: [string, string][] = [
  [PKG + 'client/index.ts', 'secret-mask/plugin.js'],
  [PKG + 'client/secret-rule.ts', 'secret-mask/secret-rule.js'],
  [PKG + 'client/credential-scanner.ts', 'secret-mask/credential-scanner.js'],
  [PKG + 'client/credential-formats.ts', 'ported/packages/client/ui-secret-mask/src/client/credential-formats.ts'],
  [PKG + 'client/credential-masks.ts', 'ported/packages/client/ui-secret-mask/src/client/credential-masks.ts'],
  [PKG + 'client/format-tables.ts', 'ported/packages/client/ui-secret-mask/src/client/format-tables.ts'],
  [PKG + 'client/locales.ts', 'client-modules/packages/client/ui-secret-mask/src/client/locales.js'],
  [PKG + 'index.ts', 'ported/packages/client/ui-secret-mask/src/index.ts'],
  [CONV + 'conversation/user-text-registry.ts', 'client-modules/packages/client/ui-conversation/src/client/conversation/user-text-registry.js'],
  [CONV + 'user-text/whitespace-rules.ts', 'client-modules/packages/client/ui-conversation/src/client/user-text/whitespace-rules.js'],
  [CONV + 'conversation/assembly.ts', 'composer/ui-conversation.js'],
]
// [importer file name suffix, original file, product file]: identity-only redirects of React components.
const BY_IMPORTER: [string, string, string][] = [
  ['ui-secret-mask/tests/browser-plugin.client.spec.ts', PKG + 'client/SecretText.tsx', 'secret-mask/SecretText.js'],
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
      'packages/client/ui-secret-mask/tests/browser-plugin.client.spec.ts',
      'packages/client/ui-secret-mask/tests/secret-rule.client.spec.ts',
      'packages/client/ui-secret-mask/tests/secret-rule-equivalence.client.spec.ts',
    ],
  },
})
