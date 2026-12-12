import {scanSource, readBaseline} from '../../../dsh-rust-port/tools/thread-policy.mjs';
import {readFileSync, readdirSync} from 'node:fs';
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const base = JSON.parse(readFileSync(FACTORY+'/dsh-rust-port/inventory/thread-policy-baseline.json','utf8'));
for (const f of readdirSync('desktop/src').filter(f=>f.endsWith('.rs'))) {
  const rel='desktop/src/'+f;
  const now=scanSource(rel, readFileSync('desktop/src/'+f,'utf8')).counts;
  let old={}; try { old=scanSource(rel, readFileSync('orig/src/'+f,'utf8')).counts; } catch {}
  const b=base.files?.[rel]||{};
  for (const k of Object.keys(now)) if ((now[k]||0)!==(old[k]||0) || (now[k]||0)>(b[k]||0)) console.log(rel,k,'orig',old[k]||0,'now',now[k],'baseline',b[k]||0);
}
