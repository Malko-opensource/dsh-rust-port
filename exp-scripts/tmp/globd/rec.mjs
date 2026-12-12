import { mkdtempSync, mkdirSync, writeFileSync, symlinkSync, realpathSync, globSync } from 'node:fs'
import { join, relative } from 'node:path'
import { tmpdir } from 'node:os'
const top = realpathSync(mkdtempSync(join(tmpdir(), 'globd-')))
const b = join(top, 'b')
mkdirSync(join(b, 'real/sub'), { recursive: true }); mkdirSync(join(top, 'target'))
writeFileSync(join(top, 'target/file'), 'x'); writeFileSync(join(b, 'real/file'), 'y'); writeFileSync(join(b, 'real/sub/file'), 'z')
symlinkSync('../target', join(b, 'link')); symlinkSync('../../target', join(b, 'real/rlink'))
const out = {}
for (const p of ['*', '*/*', 'real/*', '**', 'l*', 're*/*', '*/s*']) {
  out[p] = globSync(join(b, p), { withFileTypes: true }).filter(e => e.isDirectory()).map(e => relative(b, join(e.parentPath, e.name))).sort()
}
console.log(process.version, JSON.stringify(out))
