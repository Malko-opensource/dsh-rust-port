// Replays the ORIGINAL ui-message-feedback client specs (run in place from the original install) against the
// product port in app/src/message-feedback. Modelled on ../session-controller/replay.config.mts.
// Usage, from the product root:
//   npx vitest run --config tools/ui-test/experimental/message-feedback/replay.config.mts --maxWorkers=2
// Replayed here (in each spec's own environment: browser-plugin.client.spec.tsx opts into jsdom but renders nothing,
// the rest run in node): browser-plugin, controller, dialog, styles. styles.client.spec.ts reads the ORIGINAL
// stylesheets from disk by URL (no import), so it checks the original text; the port imports
// app/src/ported/packages/client/ui-message-feedback/src/client/*.module.css, byte-identical to it (cmp).
// NOT replayed here: feedback-dialog.client.spec.tsx and message-feedback-actions.client.spec.tsx render the React
// components through @testing-library/react; the redirect cannot swap a React component for a Svelte one, so their
// cases run as parity tests in tools/ui-test/experimental/message-feedback.test.js.
// Code under test: every module the specs reach under the original's packages/client/ui-message-feedback/src/client/**
// resolves to the product port (first existing of the PORTS candidates, .js then .ts; a .tsx component module resolves to
// a wrapper re-exporting the Svelte port under the original export name, see TSX_EXPORTS). Spec identity checks such
// as `entry.component === X` therefore compare against the Svelte components the port registers.
// SINGLETONS: only cordis and the client store are forced to ONE copy, the product's. Everything else the specs import
// (SlotRegistry, LocaleRuntime, TestRemote, RemoteMock, @testing-library/react) is the original.
// Set REPLAY_TRACE=1 to print each redirect.
import { existsSync } from 'node:fs'
import { resolve, sep } from 'node:path'
import { defineConfig } from 'vitest/config'
import { svelte } from '/Volumes/Backup/dsh-rust-port/node_modules/@sveltejs/vite-plugin-svelte/src/index.js'
import tsconfigPaths from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/node_modules/vite-tsconfig-paths/dist/index.js'
import { standardDecoratorPlugin, vitestExecArgv } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/vitest.shared.ts'

const ORIG = '/Volumes/Backup/dsh-rust-port-checks/original-841f76d'
const PRODUCT = '/Volumes/Backup/dsh-rust-port/app/src'
const PKG = 'packages/client/ui-message-feedback'

// [original source folder, product candidates (folder roots; tried in order with .js then .ts)]
const PORTS: [string, string[]][] = [
  [PKG + '/src/client/', [
    'message-feedback/',
    'client-modules/' + PKG + '/src/client/',
    'ported/' + PKG + '/src/client/',
  ]],
]
// Original .tsx component modules: [rel path, {export name: Svelte file under the first PORTS candidate}]
const TSX_EXPORTS: Record<string, Record<string, string>> = {
  FeedbackDialog: { FeedbackDialog: 'FeedbackDialog.svelte' },
  MessageFeedbackActions: { MessageFeedbackActions: 'MessageFeedbackActions.svelte' },
}
// [original file, product file]
const SINGLETONS: [string, string][] = [
  ['vendor/cordis/src/index.ts', 'ported/vendor/cordis/src/index.js'],
  ['packages/client/store/src/index.ts', 'ported/packages/client/store/src/index.ts'],
]
const WRAPPER = '\0replay-svelte:'

const PACKAGE_SRC = resolve(ORIG, 'packages/client/ui-message-feedback/src') + sep
const LOCALE_MODULE = /[\\/]locales\.ts$/

function portOf(file: string): string | undefined {
  for (const [from, to] of SINGLETONS) if (file === resolve(ORIG, from)) return resolve(PRODUCT, to)
  for (const [folder, candidates] of PORTS) {
    const base = resolve(ORIG, folder) + sep
    if (!file.startsWith(base)) continue
    const rel = file.slice(base.length).replace(/\.tsx?$/, '')
    if (file.endsWith('.tsx') && TSX_EXPORTS[rel] !== undefined) return WRAPPER + resolve(PRODUCT, candidates[0]) + '|' + rel
    for (const candidate of candidates) {
      for (const ext of ['.js', '.ts']) {
        const target = resolve(PRODUCT, candidate, rel + ext)
        if (existsSync(target)) return target
      }
    }
    if (file.endsWith('.css')) return undefined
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
        if (source.startsWith(WRAPPER)) return source
        if (importer?.startsWith(PRODUCT) || importer?.startsWith(WRAPPER)) return null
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
      load(id) {
        if (!id.startsWith(WRAPPER)) return null
        const [folder, rel] = id.slice(WRAPPER.length).split('|')
        return Object.entries(TSX_EXPORTS[rel]!).map(([name, file]) =>
          `export { default as ${name} } from ${JSON.stringify(resolve(folder!, file))}`).join('\n')
      },
    },
    standardDecoratorPlugin(),
    tsconfigPaths({ root: ORIG, projects: [resolve(ORIG, 'tsconfig.base.json')] }),
    svelte({ configFile: false, compilerOptions: {} }),
  ],
  test: {
    root: ORIG,
    // The original runs its client specs in node unless a spec file opts into jsdom itself.
    environment: 'node',
    execArgv: vitestExecArgv,
    include: [
      PKG + '/tests/browser-plugin.client.spec.tsx',
      PKG + '/tests/controller.client.spec.ts',
      PKG + '/tests/dialog.client.spec.ts',
      PKG + '/tests/styles.client.spec.ts',
    ],
  },
})
