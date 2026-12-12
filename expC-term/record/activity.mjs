import { prepareShellActivity } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/subprocess/subprocess-local/src/shell-activity.ts'
import { readFileSync } from 'node:fs'
const out = {}
for (const [shell, env] of [['/bin/bash', {}], ['/bin/zsh', {}], ['/bin/zsh', { ZDOTDIR: "/z d'ir" }]]) {
  const a = prepareShellActivity({ argv: [shell, '-i'], shellActivity: true }, env, 'darwin')
  const dir = a.argv.includes('--rcfile') ? a.argv[2].replace(/\/bashrc$/, '') : a.env.ZDOTDIR
  const file = shell.endsWith('bash') ? 'bashrc' : '.zshenv'
  const sub = s => s.split(dir).join('<DIR>')
  out[`${shell} ${JSON.stringify(env)}`] = { argv: a.argv.map(sub), env: Object.fromEntries(Object.entries(a.env).map(([k, v]) => [k, sub(v)])), text: sub(readFileSync(`${dir}/${file}`, 'utf8')) }
  a.dispose()
}
console.log(JSON.stringify(out, null, 1))
