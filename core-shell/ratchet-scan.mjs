// Count thread-policy kinds (non-test items) in the shell sources, with the shared tool's scanner.
import { readFileSync, readdirSync } from 'node:fs'
import { scanSource } from '../../dsh-rust-port/tools/thread-policy.mjs'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const dir = FACTORY+'/dsh-rust-port-checks/core-shell/runtime/src/plugins/shell/'
for (const name of readdirSync(dir).filter(f => f.endsWith('.rs'))) {
  const counts = scanSource(`runtime/src/plugins/shell/${name}`, readFileSync(dir + name, 'utf8')).counts
  const nonzero = Object.entries(counts).filter(([, n]) => n > 0)
  if (nonzero.length > 0) console.log(name, JSON.stringify(Object.fromEntries(nonzero)))
}
