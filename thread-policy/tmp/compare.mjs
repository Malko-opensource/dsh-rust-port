import * as next from '../tools/thread-policy.mjs';
import * as prev from '../../../dsh-rust-port/tools/thread-policy.mjs';
import {readFileSync} from 'node:fs';
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const root = FACTORY+'/dsh-rust-port';
const base = JSON.parse(readFileSync(root + '/inventory/thread-policy-baseline.json', 'utf8'));
const a = prev.scanTree(root), b = next.scanTree(root);
console.log('old tool', prev.formatTotals(a.totals), '| new tool', next.formatTotals(b.totals), '| baseline', prev.formatTotals(base.totals));
const codeRises = prev.ratchet(a, base).rises.map(r => `${r.path}:${r.kind} ${r.now}>${r.allowed}`);
console.log('rises under the old rules (new code):', codeRises.length ? codeRises.join('; ') : 'none');
const ruleRises = next.ratchet(b, base).rises.map(r => `${r.path}:${r.kind}`);
console.log('rises under the new rules:', ruleRises.length);
console.log(ruleRises.join(','));
