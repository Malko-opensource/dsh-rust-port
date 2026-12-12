// Record the original resolveWindowsExecutable on fixed cases (expected values for the Rust port).
import { resolveWindowsExecutable } from './winresolve-original.ts'
const env = { Path: "C:\\bin;'D:\\quoted dir';relative;;\"E:\\q2\"" }
const cases = [
  ['worker', 'C:\\work', env, ['C:\\bin\\worker.exe', 'C:\\bin\\worker.com'], {}],
  ['worker', 'C:\\work', env, ['C:\\work\\worker.exe', 'C:\\bin\\worker.com'], {}],
  ['worker', 'C:\\work', env, ['C:\\work\\worker.exe', 'C:\\bin\\worker.com'], { NoDefaultCurrentDirectoryInExePath: '1' }],
  ['worker', 'C:\\work', env, ['D:\\quoted dir\\worker.exe'], {}],
  ['worker', 'C:\\work', env, ['C:\\work\\relative\\worker.exe'], {}],
  ['worker', 'C:\\work', env, ['E:\\q2\\worker.com'], {}],
  ['tool.cmd', 'C:\\work', env, ['C:\\bin\\tool.cmd', 'C:\\bin\\tool.cmd.com'], {}],
  ['sub\\worker', 'C:\\work', env, ['C:\\work\\sub\\worker.com', 'C:\\bin\\worker.com'], {}],
  ['sub\\worker', 'C:\\work', env, ['C:\\bin\\worker.com'], {}],
  ['worker.', 'C:\\work', env, ['C:\\bin\\worker.com'], {}],
  ['D:tools\\worker', 'C:\\work', env, ['D:tools\\worker.exe'], {}],
  ['C:tools\\worker', 'C:\\work', env, ['C:\\work\\tools\\worker.exe', 'C:tools\\worker.exe'], {}],
  ['\\rooted\\worker', 'C:\\work', env, ['C:\\rooted\\worker.exe'], {}],
  ['\\\\srv\\share\\worker', 'C:\\work', env, ['\\\\srv\\share\\worker.exe'], {}],
  ['worker', 'C:\\work', {}, ['C:\\host\\worker.exe'], { PATH: 'C:\\host' }],
  ['worker', 'C:\\work', { path: 'C:\\lower', PATH: 'C:\\upper' }, ['C:\\lower\\worker.exe', 'C:\\upper\\worker.exe'], {}],
  ['missing', 'C:\\work', env, [], {}],
]
for (const [command, cwd, e, have, current] of cases) {
  const result = resolveWindowsExecutable(command, cwd, e, (c) => have.includes(c), current)
  console.log(JSON.stringify([command, cwd, e, have, current, result ?? null]))
}
