// screen.json -> screen_corpus.json: writes holding an unpaired surrogate become `write16` (UTF-16 units),
// since JSON parsers outside JavaScript reject unpaired surrogate escapes.
import { readFileSync, writeFileSync } from 'node:fs'
const data = JSON.parse(readFileSync(process.argv[2], 'utf8'))
const lone = /[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/
let converted = 0
for (const c of data.cases) {
  c.ops = c.ops.map(op => {
    if (op.write !== undefined && lone.test(op.write)) { converted++; return { ...op, write: undefined, write16: Array.from(op.write, (_, i) => op.write.charCodeAt(i)).slice(0, op.write.length) } }
    return op
  })
  for (const s of c.steps) for (const r of s.rows) for (const t of r.slice(0, 2)) if (lone.test(t)) throw new Error(`lone surrogate in rows of ${c.name}`)
}
writeFileSync(process.argv[3], JSON.stringify(data))
console.log('converted writes', converted)
