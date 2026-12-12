#!/usr/bin/env node
// Capture wrapper around the Rust dsh: argv, env, patches, protocol, persisted home.
import {spawn} from 'node:child_process'
import {appendFileSync, cpSync, mkdirSync, writeFileSync, existsSync} from 'node:fs'
import {join, dirname} from 'node:path'
import {fileURLToPath} from 'node:url'
const here = dirname(fileURLToPath(import.meta.url))
const out = join(here, 'runs-work', String(Date.now()) + '-' + process.pid)
mkdirSync(out, {recursive: true})
for (const dir of ['.snapshot-patches', '.replay-fixtures']) if (existsSync(join(process.cwd(), dir))) cpSync(join(process.cwd(), dir), join(out, dir), {recursive: true})
const args = process.argv.slice(2)
writeFileSync(join(out, 'argv.json'), JSON.stringify({args, cwd: process.cwd(), env: Object.fromEntries(Object.entries(process.env).filter(([k]) => k.startsWith('DSH') || k === 'TZ'))}, null, 1))
const child = spawn(join(here, 'dsh-work'), args, {stdio: ['pipe', 'pipe', 'pipe'], env: process.env})
process.stdin.on('data', d => { appendFileSync(join(out, 'stdin.jsonl'), d); child.stdin.write(d) })
process.stdin.on('end', () => child.stdin.end())
child.stdout.on('data', d => { appendFileSync(join(out, 'stdout.jsonl'), d); process.stdout.write(d) })
child.stderr.on('data', d => { appendFileSync(join(out, 'stderr.txt'), d); process.stderr.write(d) })
child.on('exit', (code, signal) => {
  const home = process.env.DSH_HOME
  if (home && existsSync(home)) cpSync(home, join(out, 'home'), {recursive: true})
  writeFileSync(join(out, 'exit.json'), JSON.stringify({code, signal}))
  process.exit(code ?? 1)
})
process.on('SIGTERM', () => child.kill('SIGTERM'))
