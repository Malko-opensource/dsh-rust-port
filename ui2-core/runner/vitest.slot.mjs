// The session-host patches plus the proposed slot-bindings.js SessionProvider fix, served by a load hook.
import {readFileSync} from 'node:fs';
import patched from './vitest.patched.mjs';
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const PRODUCT=FACTORY+'/dsh-rust-port/app/src/slot-bindings.js';
// Own optimizer cache: concurrent experimental runs of other agents lock the shared one.
export default {...patched,cacheDir:process.env.HOME+'/dsh-build/ui2-vite-cache',plugins:[{name:'slot-bindings-fix',enforce:'pre',load(id){
  return id.split('?')[0]===PRODUCT ? readFileSync(FACTORY+'/dsh-rust-port-checks/ui2-core/runner/slot-bindings.v2.js','utf8') : null;
}},...patched.plugins]};
