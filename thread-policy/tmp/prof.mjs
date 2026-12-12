import {scanSource} from '../tools/thread-policy.mjs';
import {readFileSync} from 'node:fs';
const files = process.argv.slice(2);
for (const f of files) { const t = Date.now(); const text = readFileSync(f, 'utf8'); const r0 = Date.now(); scanSource(f, text); console.log(f, text.length, 'read', r0 - t, 'scan', Date.now() - r0); }
