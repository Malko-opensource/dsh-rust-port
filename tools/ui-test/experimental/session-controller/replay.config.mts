// Replays the ORIGINAL client specs (run in place from the original install) against the product port.
// Usage, from the product root:
//   npx vitest run --config tools/ui-test/experimental/session-controller/replay.config.mts --maxWorkers=2 <spec name filter>
// Full result: 18 spec files run under the product's vitest (5.1.2). sessions-service.client.spec.ts must run under
// the original's pinned vitest 4.1.11, because vitest 5 reserves the test-context name `bench` that the spec uses
// for its own `.extend` fixture (every test fails before its body under 5.x):
//   ../dsh-rust-port-checks/original-841f76d/node_modules/.bin/vitest run \
//     --config tools/ui-test/experimental/session-controller/replay.config.mts sessions-service
// (586 + 48 = 634 tests, equal to the original's own counts.)
// Code under test: every module the specs reach under the original's
//   packages/api/session-controller/src/client/** and packages/api/remote-access/src/client/**
// resolves to the product port (first existing of the PORTS candidates).
// SINGLETONS: only cordis and the client store are forced to ONE copy, the product's, so original test-support code
// and the port share one cordis Context and one store. Nothing else is unified: the specs and their test support
// import the ORIGINAL Typert protocol and the ORIGINAL gateway client, while the port imports the product copies
// (app/src/gateway/protocol, app/src/gateway/client). In particular transport.client.spec.ts wraps the ported
// adapter in the ORIGINAL RemoteStream, so the product gateway's RemoteStream retry/reconnect loop is NOT covered by
// that spec. Everything else (vitest, remote-mock, client-test-runtime, brand, llm, ...) is the original.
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
  ['packages/api/session-controller/src/client/', [
    'session-controller/',
    'client-modules/packages/api/session-controller/src/client/',
    'ported/packages/api/session-controller/src/client/',
  ]],
  ['packages/api/remote-access/src/client/', [
    'remote-access/',
    'client-modules/packages/api/remote-access/src/client/',
  ]],
]
// [original file, product file]
const SINGLETONS: [string, string][] = [
  ['vendor/cordis/src/index.ts', 'ported/vendor/cordis/src/index.js'],
  ['packages/client/store/src/index.ts', 'ported/packages/client/store/src/index.ts'],
]

function portOf(file: string): string | undefined {
  for (const [from, to] of SINGLETONS) if (file === resolve(ORIG, from)) return resolve(PRODUCT, to)
  for (const [folder, candidates] of PORTS) {
    const base = resolve(ORIG, folder) + sep
    if (!file.startsWith(base)) continue
    const rel = file.slice(base.length).replace(/\.tsx?$/, '')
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
        if (port !== undefined && process.env.REPLAY_TRACE) console.error("replay:", resolved.id, "->", port)
        return port === undefined ? null : port
      },
    },
    standardDecoratorPlugin(),
    tsconfigPaths({ root: ORIG, projects: [resolve(ORIG, 'tsconfig.base.json')] }),
  ],
  test: {
    root: ORIG,
    // The original runs its client specs in node unless a spec file opts into jsdom itself.
    environment: 'node',
    execArgv: vitestExecArgv,
    include: [
      'packages/api/session-controller/tests/*.client.spec.ts',
      'packages/api/remote-access/tests/*.client.spec.ts',
    ],
  },
})
