import { execFileSync } from 'node:child_process'
const N26 = '/opt/homebrew/Cellar/node/26.13.1_3/bin/node'
const ok = p => { try { new RegExp(p); return true } catch { return false } }
const ok26 = p => execFileSync(N26, ['-e', 'try{new RegExp(process.argv[1]);console.log(1)}catch{console.log(0)}', p]).toString().trim() === '1'
const bad = p => ok(p) && !ok26(p)
let p = process.argv[2]
let changed = true
while (changed) { changed = false; for (let len = 8; len >= 1; len = len >> 1) for (let i = 0; i + len <= p.length; i++) { const q = p.slice(0, i) + p.slice(i + len); if (bad(q)) { p = q; changed = true; i-- } } }
console.log(JSON.stringify(p))
