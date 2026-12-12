// Windows-flavour oracle: `--import` this so the original's `node:path` / `path` imports resolve
// to `path.win32` (drive letters, UNC roots, backslash separators) while recording on macOS.
import { registerHooks } from 'node:module'
const shim = new URL('./win32-path-shim.mjs', import.meta.url).href
registerHooks({
  resolve(specifier, context, nextResolve) {
    if ((specifier === 'node:path' || specifier === 'path') && context.parentURL !== shim) {
      return { url: shim, shortCircuit: true }
    }
    return nextResolve(specifier, context)
  },
})
