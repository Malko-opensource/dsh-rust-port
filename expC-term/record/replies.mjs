// Host replies (onData) of @xterm/headless 6 for the queries the bash session answers, as terminal-bash builds it.
import { createRequire } from 'node:module'
const req = createRequire('/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/terminal/terminal-bash/package.json')
const { Terminal } = req('@xterm/headless')
const inputs = ['\x1b[6n', 'ab\x1b[6n', 'ab\r\ncd\x1b[?6n', '\x1b[5n', '\x1b[c', '\x1b[0c', '\x1b[1c', '\x1b[>c', '\x1b[>0c', '\x1b[>1c',
  '\x1b[3;7H\x1b[6n', 'x'.repeat(12) + '\x1b[6n', '\x1b[7n', '\x1b[?5n', 'q\x1b[6n\x1b[c\x1b[5n', '\x1b[6', 'n']
const cases = []
for (const write of inputs) {
  const t = new Terminal({ cols: 10, rows: 4, scrollback: 0, allowProposedApi: true })
  const replies = []
  t.onData(d => replies.push(d))
  await new Promise(r => t.write(write, r))
  cases.push({ write, replies })
  t.dispose()
}
// One terminal across split writes.
const t = new Terminal({ cols: 10, rows: 4, scrollback: 0 })
const split = []
t.onData(d => split.push(d))
await new Promise(r => t.write('ab\x1b[', r)); await new Promise(r => t.write('6n', r))
cases.push({ write: ['ab\x1b[', '6n'], replies: split })
console.log(JSON.stringify({ node: process.version, cases }))
