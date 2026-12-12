// Resolve '@deepseek-ai/cordis' to its TypeScript source, as the original's vitest does: its
// built lib omits `export const enum FiberState`, which packages/settings/settings imports.
// Run after tsx: node --import <tsx> --import ./cordis-src.mjs settings-form-check.mjs
import { register } from 'node:module'
const source = 'file:///Volumes/Backup/dsh-rust-port-checks/original-841f76d/vendor/cordis/src/index.ts'
register('data:text/javascript,' + encodeURIComponent(
  `export async function resolve(specifier, context, next) {
    if (specifier === '@deepseek-ai/cordis') return { url: ${JSON.stringify(source)}, shortCircuit: true }
    return next(specifier, context)
  }`))
