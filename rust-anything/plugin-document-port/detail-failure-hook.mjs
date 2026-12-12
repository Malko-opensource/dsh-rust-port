// Loaded with NODE_OPTIONS=--import=<this file> (or `node --import`). It imports `DetailFailure`
// from @deepseek-ai/dsh-plugin-detail resolved as the pinned, unchanged caller
// (packages/boot/plugin-market/src/index.ts) resolves it, so the port throws the very class
// that caller's `instanceof DetailFailure` checks. When this crate's generated index.cjs loads,
// one line is appended that hands its exports to detail-failure.cjs `install`; the file on disk
// stays exactly as `rust-anything refresh` writes it.
import { createRequire, registerHooks } from 'node:module'
import { pathToFileURL } from 'node:url'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const CALLER = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/boot/plugin-market/src/index.ts'
const entry = createRequire(CALLER).resolve('@deepseek-ai/dsh-plugin-detail')
const { DetailFailure } = await import(pathToFileURL(entry).href)
globalThis[Symbol.for('rust-anything.plugin-detail.DetailFailure')] = DetailFailure
const target = new URL('./index.cjs', import.meta.url).href
registerHooks({
  load(url, context, nextLoad) {
    const result = nextLoad(url, context)
    if (url !== target) return result
    const source = String(result.source ?? '') +
      "\n;require('./detail-failure.cjs').install(module.exports)\n"
    return { ...result, format: 'commonjs', source }
  },
})
