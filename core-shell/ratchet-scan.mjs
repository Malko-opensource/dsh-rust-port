// Count thread-policy kinds (non-test items) in the shell sources, with the shared tool's scanner.
import { readFileSync, readdirSync } from 'node:fs'
import { scanSource } from '/Volumes/Backup/dsh-rust-port/tools/thread-policy.mjs'
const dir = '/Volumes/Backup/dsh-rust-port-checks/core-shell/runtime/src/plugins/shell/'
for (const name of readdirSync(dir).filter(f => f.endsWith('.rs'))) {
  const counts = scanSource(`runtime/src/plugins/shell/${name}`, readFileSync(dir + name, 'utf8')).counts
  const nonzero = Object.entries(counts).filter(([, n]) => n > 0)
  if (nonzero.length > 0) console.log(name, JSON.stringify(Object.fromEntries(nonzero)))
}
