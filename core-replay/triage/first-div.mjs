// Prints, per failing scenario, the first failure line and the first diff hunk lines.
import {readFileSync} from 'node:fs';
const r = JSON.parse(readFileSync(process.argv[2], 'utf8'));
const only = process.argv[3];
for (const f of r.testResults) for (const t of f.assertionResults) {
  if (t.status !== 'failed') continue;
  const name = (t.fullName || t.title).replace(/.*replays /, '').replace(/ through.*/, '');
  if (only && name !== only) continue;
  const msg = String(t.failureMessages[0] ?? '');
  const lines = msg.split('\n');
  const first = lines[0].slice(0, 200);
  // first changed lines of the diff
  const idx = lines.findIndex(l => /^\s*[-+] /.test(l) && !/Expected|Received/.test(l));
  const ctx = idx >= 0 ? lines.slice(Math.max(0, idx - (only ? 30 : 4)), idx + (only ? 30 : 4)).map(l => l.slice(0, only ? 400 : 200)).join('\n') : '';
  console.log('### ' + name + '\n' + first + '\n' + ctx + '\n');
}
