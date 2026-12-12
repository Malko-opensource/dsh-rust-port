// Records tool-terminal's render.ts over a generated grid (Node 24.22.3, --experimental-transform-types).
import { writeFileSync } from 'node:fs'
import * as r from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/experimental/tool-terminal/src/render.ts'
const texts = ['', 'a', 'hello world', 'line1\nline2\n', '한국어 출력입니다', '😀 emoji 👨‍👩‍👧 family', 'é́ combining', 'x'.repeat(40), '가'.repeat(30), 'tail\n', '\n', 'mixed 한글 and ascii\nsecond 줄\n']
const sizes = [1, 2, 3, 5, 8, 13, 19, 20, 21, 25, 30, 40, 64, 100, 1000]
const statuses = [{ kind: 'running' }, { kind: 'exited', exitCode: 0, signal: null }, { kind: 'exited', exitCode: null, signal: 'SIGKILL' }, { kind: 'exited', exitCode: 137, signal: 'SIGTERM' }]
const rows = []
const rec = (fn, input, out) => rows.push({ fn, input, out })
for (const t of texts) for (const m of sizes) rec('boundTerminalText', { text: t, maxBytes: m }, r.boundTerminalText(t, m))
for (const t of texts) for (const m of sizes) for (const name of [undefined, '빌드', 'dev']) {
  const input = { sessionId: 'term-1', ...(name === undefined ? {} : { name }), type: 'bash', status: { kind: 'running' }, motd: t }
  rec('renderSpawn', { result: input, maxBytes: m }, r.renderSpawn(input, m))
}
for (const t of texts) for (const m of sizes) for (const s of statuses) for (const truncated of [false, true]) for (const waitReason of ['stdin_read', 'timeout']) {
  const input = { viewport: t, waitReason, sessionStatus: s, truncated }
  rec('renderSend', { result: input, maxBytes: m }, r.renderSend(input, m))
}
for (const t of texts) for (const truncated of [false, true]) rec('renderSendRead', { read: { delta: t, truncated } }, r.renderSendRead({ delta: t, truncated }))
for (const t of texts) for (const m of sizes) for (const truncated of [false, true]) {
  const input = { text: t, totalLines: 120, lineBegin: 3, lineEnd: 42, truncated }
  rec('renderRead', { result: input, maxBytes: m }, r.renderRead(input, m))
}
const sessions = [
  [],
  [{ sessionId: 's1', type: 'bash', status: { kind: 'running' }, pid: 4242 }],
  [{ sessionId: 's1', name: '서버', type: 'bash', status: { kind: 'running' } }, { sessionId: 's2', type: 'pwsh', pid: 7, status: { kind: 'exited', exitCode: 1, signal: null } }, { sessionId: 's3', type: 'zsh', status: { kind: 'exited', exitCode: null, signal: 'SIGHUP' } }],
]
for (const list of sessions) for (const m of sizes) rec('renderList', { sessions: list, maxBytes: m }, r.renderList(list, m))
writeFileSync(process.argv[2], JSON.stringify({ node: process.version, rows }))
console.log(process.version, rows.length)
