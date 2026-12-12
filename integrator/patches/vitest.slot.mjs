// The session-host patches plus the proposed slot-bindings.js SessionProvider fix, served by a load hook.
import {readFileSync} from 'node:fs';
import patched from './vitest.patched.mjs';
const PRODUCT='/Volumes/Backup/dsh-rust-port/app/src/slot-bindings.js';
export default {...patched,plugins:[{name:'slot-bindings-fix',enforce:'pre',load(id){
  return id.split('?')[0]===PRODUCT ? readFileSync('/private/tmp/claude-501/s/137801437266/scratchpad/slot-bindings.v2.js','utf8') : null;
}},...patched.plugins]};
