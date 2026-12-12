// Compare two vitest JSON reports: tests the baseline passed that now fail are regressions.
import {readFileSync} from 'node:fs';
const load=p=>{const r=JSON.parse(readFileSync(p,'utf8'));const m=new Map();
  for(const f of r.testResults)for(const a of f.assertionResults)m.set(f.name.split('/').pop()+' :: '+a.fullName,a.status);return m;};
const base=load(process.argv[2]),now=load(process.argv[3]);
const failed=[...now].filter(([,s])=>s==='failed');
console.log('after failed:',failed.length);
for(const [k] of failed) console.log('  F',k,'| baseline:',base.get(k)??'absent');
const reg=failed.filter(([k])=>base.get(k)==='passed');
console.log('regressions (baseline passed, now failed):',reg.length);
for(const [k] of reg) console.log('  R',k);
