import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const O=FACTORY+'/dsh-rust-port-checks/original-841f76d/';
const { default: z } = await import(O+'vendor/schemastery/lib/index.mjs');
const S = z.object({ root: z.string(), cleanupPeriodDays: z.number().step(1).min(0).default(30) });
for (const c of [{cleanupPeriodDays:-1},{cleanupPeriodDays:1.5},{root:1},{cleanupPeriodDays:'x'},{},undefined,null,{root:'a',x:1}]) {
  try { console.log(JSON.stringify(c), '=>', JSON.stringify(S(c))) } catch (e) { console.log(JSON.stringify(c), 'ERR', e.message) }
}
const P = z.object({ maxInlineTokens: z.number() });
for (const c of [{maxInlineTokens:'x'},{maxInlineTokens:-1},{maxInlineTokens:1.5},{},undefined]) {
  try { console.log(JSON.stringify(c), '=>', JSON.stringify(P(c))) } catch (e) { console.log(JSON.stringify(c), 'ERR', e.message) }
}
