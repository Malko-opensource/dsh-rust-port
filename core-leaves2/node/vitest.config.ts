import tsconfigPaths from '/Users/potato-m6/factory/dsh-rust-port-checks/original-841f76d/node_modules/vite-tsconfig-paths/dist/index.js'
import { defineConfig } from '/Users/potato-m6/factory/dsh-rust-port-checks/original-841f76d/node_modules/vitest/dist/config.js'
import { standardDecoratorPlugin } from '/Users/potato-m6/factory/dsh-rust-port-checks/original-841f76d/vitest.shared.ts'
export default defineConfig({
  root: '/Users/potato-m6/factory/dsh-rust-port-checks/original-841f76d',
  plugins: [tsconfigPaths({ root: '/Users/potato-m6/factory/dsh-rust-port-checks/original-841f76d', projects: ['./tsconfig.base.json'] }), standardDecoratorPlugin()],
  test: { include: ['**/*.spec.ts'], dir: '/Users/potato-m6/factory/dsh-rust-port-checks/core-leaves2/node' },
})
