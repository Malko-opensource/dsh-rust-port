import { TerminalSanitizer, normalizeTerminalText } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/terminal/terminal-bash/src/sanitize.ts'
let seed = 7
const rand = n => { seed = (seed * 1103515245 + 12345) % 2147483648; return seed % n }
const atoms = ['a', 'b', 'ls\r\n', '\r', '\n', '\r\n', '\x07', 'dsh> ', '\x1b]133;D;0\x07', '\x1b]133;D;1\x1b\\', '\x1b]0;title\x07', '\x1b[31m', '\x1b[0m', '\x1b[?2004h', '\x1b[', '\x1b]', '\x1b', '\\', 'm', '한글', '😀', '\x1bc', '\x1bx', 'é', '\x1b]8;;http://x\x07', 'long-' + 'z'.repeat(40)]
const cases = []
// Fixed cases: both OSC terminators present (the nearer one ends the string), split terminators, discard modes.
for (const chunks of [
  ['\x1b]0;a\x1b\\kept\x07tail'], ['\x1b]0;a\x07kept\x1b\\tail'], ['\x1b]133;D;0\x1b\\dsh> x\x07y'],
  ['\x1b]0;t', 'itle\x1b', '\\after'], ['\x1b[3', '1mred\x1b[0m'], ['\x1b]', '133;D;7\x07', 'dsh', '> '],
]) {
  for (const max of [8, 4096]) {
    const s = new TerminalSanitizer(max)
    const outputs = chunks.map(ch => s.push(ch))
    cases.push({ max, chunks, outputs, flush: s.flush() })
  }
}
for (let c = 0; c < 400; c++) {
  const max = [8, 16, 64, 4096][rand(4)]
  const n = 1 + rand(12)
  let text = ''
  for (let i = 0; i < n; i++) text += atoms[rand(atoms.length)]
  // split into chunks at code-point boundaries
  const cps = Array.from(text)
  const chunks = []
  let i = 0
  while (i < cps.length) { const k = 1 + rand(6); chunks.push(cps.slice(i, i + k).join('')); i += k }
  const s = new TerminalSanitizer(max)
  const outputs = chunks.map(ch => s.push(ch))
  cases.push({ max, chunks, outputs, flush: s.flush() })
}
const normal = ['a\r\nb', 'a\rb', '\r\r\n', 'x\x07y', ''].map(t => [t, normalizeTerminalText(t)])
console.log(JSON.stringify({ node: process.version, cases, normal }))
