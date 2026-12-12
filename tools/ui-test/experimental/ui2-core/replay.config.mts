// Replays the ORIGINAL ui-conversation submit-machine spec (run in place from the original install) against the
// modules the product composer runs: the input machine (client-modules .../input/machine.js, which the ported
// input shell app/src/composer/input/facade.js drives) and the plain-text reference scan
// (the carried ported/.../input/decorations.ts the editor's text-ref decoration uses). Modelled on
// ../commands/replay.config.mts.
// Usage, from the product root:
//   npx vitest run --config tools/ui-test/experimental/ui2-core/replay.config.mts
// Type-only contract modules fall back to the carried copies. Set REPLAY_TRACE=1 to print each redirect.
import { ORIGINAL_ROOT, PORT_ROOT } from '../../../sibling-repos.mjs'
import { existsSync } from 'node:fs'
import { resolve } from 'node:path'
import { defineConfig } from 'vitest/config'
import tsconfigPaths from '../../../../../dsh-rust-port-checks/original-841f76d/node_modules/vite-tsconfig-paths/dist/index.js'
import { standardDecoratorPlugin, vitestExecArgv } from '../../../../../dsh-rust-port-checks/original-841f76d/vitest.shared.ts'

const ORIG = process.env.DSH_ORIGINAL_ROOT ?? ORIGINAL_ROOT
const PRODUCT = resolve(PORT_ROOT, 'app/src')
const SRC = resolve(ORIG, 'packages/client/ui-conversation/src/client') + '/'
const CARRIED = resolve(PRODUCT, 'client-modules/packages/client/ui-conversation/src/client') + '/'
// [original file under src/client, product file]
const PORTS: [string, string][] = [
  ['input/machine.ts', resolve(CARRIED, 'input/machine.js')],
  ['input/decorations.ts', resolve(PRODUCT, 'ported/packages/client/ui-conversation/src/client/input/decorations.ts')],
]

function portOf(file: string): string | undefined {
  if (!file.startsWith(SRC)) return undefined
  const rel = file.slice(SRC.length)
  const port = PORTS.find(([from]) => from === rel)
  if (port !== undefined) return port[1]
  const carried = resolve(CARRIED, rel.replace(/\.tsx?$/, '.js'))
  return existsSync(carried) ? carried : undefined
}

export default defineConfig({
  root: ORIG,
  cacheDir: resolve(PORT_ROOT, 'node_modules/.vite-replay-ui2-core'),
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
        return port ?? null
      },
    },
    standardDecoratorPlugin(),
    tsconfigPaths({ root: ORIG, projects: [resolve(ORIG, 'tsconfig.base.json')] }),
  ],
  test: {
    root: ORIG,
    environment: 'node',
    execArgv: vitestExecArgv,
    include: ['packages/client/ui-conversation/tests/submit-machine.client.spec.ts'],
  },
})
