// Replays the ORIGINAL ui-agent-team client specs (run in place from the original install) against the product port.
// Modelled on tools/ui-test/experimental/session-controller/replay.config.mts (read its header).
// Usage, from the product root:
//   npx vitest run --config tools/ui-test/experimental/agent-team/replay.config.mts --maxWorkers=2
// Replayed: browser-plugin.client.spec.ts (5 tests, node environment as in the original). The five .tsx specs render
// the React components with @testing-library/react; a redirect cannot swap them for Svelte components, so their cases
// are replayed through parity instead (tools/ui-test/experimental/agent-team-parity.test.js).
// Code under test: every module the spec reaches under the original's packages/client/ui-agent-team/src/client/**
// resolves to the product port (app/src/agent-team/<same name>.js: index, mount and one module per .tsx file that
// re-exports its Svelte components), else to the carried copy (ported/.../ui-agent-team/src/client: locales.ts,
// team-board-store.ts); src/index.ts (the inert node half) resolves to ported/.../ui-agent-team/src/index.ts.
// SINGLETONS: cordis and the client store, as in the session-controller replay. Everything else (vitest, the
// SlotRegistry and LocaleRuntime of the original, client-test-runtime's TestRemote, brand, ui-slots) is the original.
// The Svelte plugin compiles the port's .svelte modules (the spec only compares component identities).
// Set REPLAY_TRACE=1 to print each redirect.
import { existsSync } from 'node:fs'
import { resolve, sep } from 'node:path'
import { defineConfig } from 'vitest/config'
import { svelte } from '/Volumes/Backup/dsh-rust-port/node_modules/@sveltejs/vite-plugin-svelte/src/index.js'
import tsconfigPaths from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/node_modules/vite-tsconfig-paths/dist/index.js'
import { standardDecoratorPlugin, vitestExecArgv } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/vitest.shared.ts'

const ORIG = '/Volumes/Backup/dsh-rust-port-checks/original-841f76d'
const PRODUCT = '/Volumes/Backup/dsh-rust-port/app/src'

// [original source folder, product candidates (folder roots; tried in order with .js then .ts)]
const PORTS: [string, string[]][] = [
  ['packages/client/ui-agent-team/src/client/', [
    'agent-team/',
    'ported/packages/client/ui-agent-team/src/client/',
  ]],
]
// [original file, product file]
const SINGLETONS: [string, string][] = [
  ['vendor/cordis/src/index.ts', 'ported/vendor/cordis/src/index.js'],
  ['packages/client/store/src/index.ts', 'ported/packages/client/store/src/index.ts'],
  ['packages/client/ui-agent-team/src/index.ts', 'ported/packages/client/ui-agent-team/src/index.ts'],
]

function portOf(file: string): string | undefined {
  for (const [from, to] of SINGLETONS) if (file === resolve(ORIG, from)) return resolve(PRODUCT, to)
  for (const [folder, candidates] of PORTS) {
    const base = resolve(ORIG, folder) + sep
    if (!file.startsWith(base)) continue
    const rel = file.slice(base.length).replace(/\.(tsx?|css)$/, '')
    if (file.endsWith('.css')) return undefined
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
    // The original runs its client specs in node unless a spec file opts into jsdom itself.
    environment: 'node',
    execArgv: vitestExecArgv,
    include: ['packages/client/ui-agent-team/tests/browser-plugin.client.spec.ts'],
  },
})
