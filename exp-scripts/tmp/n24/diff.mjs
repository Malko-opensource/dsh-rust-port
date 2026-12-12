import { readFileSync } from 'node:fs'
const a = JSON.parse(readFileSync(process.argv[2])), b = JSON.parse(readFileSync(process.argv[3]))
console.log(a.node, a.v8, 'vs', b.node, b.v8, 'cases', a.cases.length, b.cases.length, 'long', a.long.length, b.long.length)
const m = new Map(b.cases.map(([p, r, x]) => [p + (x ? '\0x' : ''), r]))
let d = 0
for (const [p, r, x] of a.cases) { const r2 = m.get(p + (x ? '\0x' : '')); if (r !== r2) { d++; if (d < 60) console.log('case', JSON.stringify(p), x ? 'extra' : '', r, r2) } }
a.long.forEach((x, i) => { if (JSON.stringify(x) !== JSON.stringify(b.long[i])) { d++; console.log('long', JSON.stringify(x.p), JSON.stringify(x.r), JSON.stringify(b.long[i]?.r)) } })
console.log('extra inputs equal', JSON.stringify(a.extra) === JSON.stringify(b.extra), 'inputs equal', JSON.stringify(a.inputs) === JSON.stringify(b.inputs))
console.log('differences', d)
