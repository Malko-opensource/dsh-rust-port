// Spawns argv[3..] and appends every line in each direction to argv[2].
import { spawn } from 'node:child_process'
import { appendFileSync } from 'node:fs'
import { createInterface } from 'node:readline'
const [log, ...cmd] = process.argv.slice(2)
const child = spawn(cmd[0], cmd.slice(1), { stdio: ['pipe', 'pipe', 'inherit'] })
appendFileSync(log, JSON.stringify({ dir: 'spawn', pid: process.pid }) + '\n')
createInterface({ input: process.stdin }).on('line', l => { appendFileSync(log, JSON.stringify({ dir: 'c2s', pid: process.pid, line: JSON.parse(l) }) + '\n'); child.stdin.write(l + '\n') })
process.stdin.on('end', () => { appendFileSync(log, JSON.stringify({ dir: 'stdin-end', pid: process.pid }) + '\n'); child.stdin.end() })
createInterface({ input: child.stdout }).on('line', l => { appendFileSync(log, JSON.stringify({ dir: 's2c', pid: process.pid, line: JSON.parse(l) }) + '\n'); process.stdout.write(l + '\n') })
child.on('exit', c => process.exit(c ?? 0))
for (const s of ['SIGTERM']) process.on(s, () => { appendFileSync(log, JSON.stringify({ dir: s, pid: process.pid }) + '\n'); child.kill(s); process.exit(143) })
