// Copy an original module with relative imports made absolute and extra names exported.
import fs from 'node:fs'; import path from 'node:path'
const [src, out, ...names] = process.argv.slice(2)
const dir = path.dirname(src)
let text = fs.readFileSync(src, 'utf8').replace(/from '(\.{1,2}\/[^']+)'/g, (_, rel) => `from '${path.resolve(dir, rel)}'`)
text += `\nexport { ${names.join(', ')} }\n`
fs.writeFileSync(out, text)
