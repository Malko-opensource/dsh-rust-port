// Records expected data from the pinned original (841f76d) for the Rust schedule tests.
import { fileURLToPath } from 'node:url'
import tsconfigPaths from '../../original-841f76d/node_modules/vite-tsconfig-paths/dist/index.js'
import { defineConfig } from '../../original-841f76d/node_modules/vitest/dist/config.js'
import { standardDecoratorPlugin } from '../../original-841f76d/vitest.shared.ts'
const root = fileURLToPath(new URL('../../original-841f76d/', import.meta.url))
export default defineConfig({
  root,
  plugins: [tsconfigPaths({ root, projects: ['./tsconfig.base.json'] }), standardDecoratorPlugin()],
  test: { include: [fileURLToPath(new URL('./*.record.ts', import.meta.url))], pool: 'forks' },
  server: { fs: { allow: [root, fileURLToPath(new URL('.', import.meta.url))] } },
})
