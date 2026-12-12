import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const A=FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/context/session-reference/src/';
for (const f of ['uri.ts','projection.ts','spill.ts','index.ts']) {
  try { const m = await import(A+f); console.log(f, Object.keys(m)) } catch (e) { console.log(f, 'ERR', e.message.slice(0,300)) }
}
