// JSON.stringify of terminal frames as the controller builds them (info spreads, error appended, sandboxMode last).
import { writeFileSync } from 'node:fs'
const shell = { path: '/bin/zsh', name: 'zsh', args: ['-i'] }
const user = { id: 't-1', shell, title: 'zsh', cwd: '/work/한글', cols: 80, rows: 24, state: 'running', exitCode: null, origin: 'user', control: 'user' }
const agent = { id: 'a-2', shell: { ...shell, path: '/usr/bin/zsh' }, title: '빌드 "x"', cwd: '/w', cols: 120, rows: 40, state: 'running', exitCode: null, origin: 'agent', control: 'agent', sandboxMode: 'workspace-write' }
const frames = [
  { type: 'snapshot', sequence: 0, screen: '\x1b[1;31m终端\x1b[0m\r\n$ ', info: user, writable: true },
  { type: 'snapshot', sequence: 7, screen: '', info: agent, writable: false, inputWindow: { maxFrameBytes: 65536, maxFrames: 8 } },
  { type: 'output', sequence: 1, data: '终端' },
  { type: 'output', sequence: 2, data: '\x00\x07\x1b[?1049h\t"\\/ 😀' },
  { type: 'state', info: { ...agent, control: 'user' }, writable: true },
  { type: 'state', info: { ...user, state: 'exited', exitCode: 130 }, writable: false },
  { type: 'state', info: { ...user, state: 'failed', error: 'spawn failed: 없음' }, writable: false },
  { type: 'state', info: { ...agent, cols: 100, rows: 30 }, writable: true },
  { type: 'ack', sequence: 3 },
  { type: 'ack', sequence: 4, refusal: 'read-only' },
  { type: 'ack', sequence: 5, refusal: 'not-running' },
]
writeFileSync(process.argv[2], JSON.stringify(frames.map(frame => ({ frame, json: JSON.stringify(frame) }))))
