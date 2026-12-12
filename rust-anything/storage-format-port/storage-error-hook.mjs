// Loaded with NODE_OPTIONS=--import=<this file> (or `node --import`). It imports `StorageError`
// from @deepseek-ai/dsh-storage resolved as the pinned format.ts resolves it (the same package
// entry its consumers import), so the port throws the class their `instanceof StorageError`
// checks. When this crate's generated index.cjs loads, one line is appended that hands its
// exports to storage-error.cjs `install`; the file on disk stays as `rust-anything refresh`
// writes it.
import { createRequire, registerHooks } from 'node:module'
import { pathToFileURL } from 'node:url'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const CALLER = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/storage/storage-json/src/format.ts'
const entry = createRequire(CALLER).resolve('@deepseek-ai/dsh-storage')
const { StorageError } = await import(pathToFileURL(entry).href)
globalThis[Symbol.for('rust-anything.storage.StorageError')] = StorageError
const target = new URL('./index.cjs', import.meta.url).href
registerHooks({
  load(url, context, nextLoad) {
    const result = nextLoad(url, context)
    if (url !== target) return result
    const source = String(result.source ?? '') +
      "\n;require('./storage-error.cjs').install(module.exports)\n"
    return { ...result, format: 'commonjs', source }
  },
})
