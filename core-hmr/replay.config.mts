// Replays the ORIGINAL client/hmr client spec (transport.client.spec.ts, run in place from the original install)
// against the product port of packages/client/hmr/src/client/index.ts
// (app/src/client-modules/packages/client/hmr/src/client/index.js). Modelled on
// tools/ui-test/experimental/ui2-core/replay.config.mts.
// Usage, from the product root (<factory>/dsh-rust-port):
//   npx vitest run --config <factory>/dsh-rust-port-checks/core-hmr/replay.config.mts
// Set REPLAY_TRACE=1 to print each redirect.
import { existsSync } from 'node:fs'
import { resolve } from 'node:path'
import { defineConfig } from '../../dsh-rust-port/node_modules/vitest/dist/config.js'
import tsconfigPaths from '../original-841f76d/node_modules/vite-tsconfig-paths/dist/index.js'
import { standardDecoratorPlugin, vitestExecArgv } from '../original-841f76d/vitest.shared.ts'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks

const ORIG = process.env.DSH_ORIGINAL_ROOT ?? FACTORY+'/dsh-rust-port-checks/original-841f76d'
const PRODUCT = process.env.DSH_PRODUCT_APP_SRC ?? FACTORY+'/dsh-rust-port/app/src'
const SRC = resolve(ORIG, 'packages/client/hmr/src/client') + '/'
const CARRIED = resolve(PRODUCT, 'client-modules/packages/client/hmr/src/client') + '/'

function portOf(file: string): string | undefined {
  if (!file.startsWith(SRC)) return undefined
  const carried = resolve(CARRIED, file.slice(SRC.length).replace(/\.tsx?$/, '.js'))
  if (!existsSync(carried)) throw new Error(`replay: no product port for ${file}`)
  return carried
}

export default defineConfig({
  root: ORIG,
  cacheDir: FACTORY+'/dsh-rust-port-checks/core-hmr/.vite-replay-client-hmr',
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
    include: ['packages/client/hmr/tests/transport.client.spec.ts'],
  },
})
