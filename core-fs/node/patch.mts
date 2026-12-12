import { parsePatch, applyHunks } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/fs/fs-patch/src/index.ts'
const parses = [
  '*** Begin Patch\n*** Add File: a.txt\n+x\n*** End Patch',
  '*** Begin Patch\r\n*** Update File: a.txt\r\n*** Move to: b.txt\r\n@@ ctx\r\n a\r\n-b\r\n+c\r\n*** End of File\r\n*** End Patch\r\n',
  "<<'EOF'\n*** Begin Patch\n*** Delete File: d.txt\n*** End Patch\nEOF",
  '*** Begin Patch\n*** Frobnicate: a\n*** End Patch',
  'no header',
  '*** Begin Patch\n*** Update File: a.txt\n*** End Patch',
  '  *** Begin Patch\n*** Add File: x\n+1\n*** End Patch  ',
]
const out: unknown[] = []
for (const p of parses) {
  try { out.push(parsePatch(p)) } catch (e) { out.push({ error: (e as Error).message }) }
}
const hunks = (parsePatch('*** Begin Patch\n*** Update File: f\n@@ two\n-three\n+THREE\n four\n*** End Patch')[0] as any).hunks
out.push(applyHunks('one\ntwo\nthree\nfour\n', hunks))
out.push(applyHunks('one\ntwo\nthree  \nfour\n', hunks))
out.push(applyHunks('one\nzzz\n', hunks))
const eof = (parsePatch('*** Begin Patch\n*** Update File: f\n@@\n-last\n+LAST\n*** End of File\n*** End Patch')[0] as any).hunks
out.push(applyHunks('last\nmid\nlast\n', eof))
console.log(JSON.stringify(out))
