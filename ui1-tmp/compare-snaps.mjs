// Compares the snapshots the port check files wrote with the original package's own __snapshots__.
import fs from 'node:fs';
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const load = file => { const exports = {}; new Function('exports', fs.readFileSync(file, 'utf8'))(exports); return exports; };
const O = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/tests/__snapshots__/';
const P = FACTORY+'/dsh-rust-port/tools/ui-test/experimental/__snapshots__/';
let same = 0, differ = 0, missing = 0;
for (const [port, spec] of [['client-ui-office-view.test.js.snap', 'selection-gestures'], ['client-ui-office-multi-view.test.js.snap', 'multi-view'], ['client-ui-office-tab-lifetime.test.js.snap', 'tab-lifetime']]) {
  const ours = load(P + port), theirs = load(O + spec + '.client.spec.tsx.snap');
  for (const [key, value] of Object.entries(theirs)) {
    const strip = k => k.replaceAll("'", ''); const mine = Object.entries(ours).find(([k]) => strip(k) === strip(spec + ' > ' + key))?.[1];
    if (mine === undefined) { missing++; console.log('missing', spec, key); }
    else if (mine === value) same++;
    else { differ++; console.log('differs', spec, key); }
  }
}
console.log({ same, differ, missing });
