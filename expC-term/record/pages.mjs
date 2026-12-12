// Records screen.ts pageLines (with its grapheme-cut tailWithin) and shells.ts findShell/discover over Node 24.22.3.
import { writeFileSync } from 'node:fs'
import { pageLines } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/api/terminal-controller/src/screen.ts'
import { findShell, discoverShells, resolveShell } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/api/terminal-controller/src/shells.ts'
const long = [
  '前缀终端', '한국어 출력입니다', '👨‍👩‍👧‍👦 family 👩🏽‍💻 dev', '🇰🇷🇯🇵🇺🇸 flags', 'e\u0301\u0302 stacked', 'ᄀᄀ각\u11A8 jamo',
  'क्षत्रिय स्त्री', 'ab\r\ncd', 'x'.repeat(50), '\u200d\u200dzwj', '🏳️‍🌈 rainbow', 'नमस्ते', 'ก่า', '\u0600\u0661 prepend', 'a\u0903b',
  '\u{1F1E6}\u{1F1E8}\u{1F1E6}', '😀\u{FE0F}\u{1F3FB}', 'ক্‍ষ', '\u0915\u094D\u200D\u0937',
]
const pages = []
const lineSets = [['first', 'second', 'third', 'fourth'], [], [''], ['', '', ''], long, ['한', '글', '줄']]
for (const lines of lineSets) for (const offset of [0, 1, 2, 9]) for (const count of [0, 1, 2, 5, 500]) for (const maxBytes of [0, 1, 3, 4, 5, 7, 12, 20, 33, 1000]) {
  pages.push({ lines, request: { offset, count, maxBytes }, out: pageLines(lines, { offset, count, maxBytes }) })
}
for (const line of long) for (let maxBytes = 0; maxBytes <= Buffer.byteLength(line) + 1; maxBytes++) {
  pages.push({ lines: [line], request: { offset: 0, count: 1, maxBytes }, out: pageLines([line], { offset: 0, count: 1, maxBytes }) })
}
const names = ['zsh', 'ZSH.EXE', '/usr/bin/bash', 'C:\\Windows\\System32\\cmd.exe', 'pwsh.exe', 'powershell', 'fish', 'nushell', '', 'bash.exe.exe', 'C:/tools/Bash.EXE']
const shells = [{ path: '/bin/zsh', name: 'zsh', args: ['-i'] }, { path: '/usr/bin/bash', name: 'bash', args: ['-i'] }, { path: 'C:\\Windows\\System32\\cmd.exe', name: 'cmd.exe', args: [] }, { path: 'C:\\pwsh\\PWSH.exe', name: 'PWSH.exe', args: ['-NoLogo'] }]
const finds = names.map(name => ({ name, out: findShell(shells, name) ?? null }))
// discoverShells over scripted providers.
const scenarios = [
  { env: { platform: 'posix', defaultShell: '/bin/zsh' }, found: { '/bin/zsh': '/bin/zsh', zsh: '/usr/bin/zsh', bash: '/bin/bash', fish: null, pwsh: null, powershell: null, cmd: null }, configured: undefined },
  { env: { platform: 'posix' }, found: { '/bin/sh': '/bin/sh', zsh: null, bash: '/usr/bin/bash', fish: '/opt/fish', pwsh: '/usr/bin/pwsh', powershell: null, cmd: null }, configured: undefined },
  { env: { platform: 'windows' }, found: { 'cmd.exe': 'C:\\Windows\\System32\\cmd.exe', zsh: null, bash: 'C:\\Git\\bin\\bash.exe', fish: null, pwsh: 'C:\\pwsh\\pwsh.exe', powershell: 'C:\\ps\\powershell.exe', cmd: 'C:\\Windows\\System32\\CMD.EXE' }, configured: undefined },
  { env: { platform: 'windows', defaultShell: 'C:\\pwsh\\PWSH.EXE' }, found: { 'C:\\pwsh\\PWSH.EXE': 'C:\\pwsh\\PWSH.EXE', zsh: null, bash: null, fish: null, pwsh: 'C:\\pwsh\\pwsh.exe', powershell: null, cmd: 'C:\\cmd.exe' }, configured: undefined },
  { env: { platform: 'posix' }, found: { mysh: '/usr/local/bin/mysh', zsh: '/bin/zsh', bash: null, fish: null, pwsh: null, powershell: null, cmd: null }, configured: { path: 'mysh', name: 'My shell', args: ['--login'] } },
  { env: { platform: 'posix' }, found: { '/bin/sh': null }, configured: undefined },
  { env: { platform: 'posix' }, found: { '/bin/sh': '/bin/sh', zsh: 'TRANSPORT', bash: null }, configured: undefined },
]
const discovered = []
for (const scenario of scenarios) {
  const calls = []
  const subprocess = {
    async terminalEnvironment() { calls.push('env'); return scenario.env },
    async resolveExecutable(path) {
      calls.push(`resolve ${path}`)
      const found = scenario.found[path]
      if (found === 'TRANSPORT') throw Object.assign(new Error('transport closed'), { name: 'SubprocessTransportError' })
      if (found === null || found === undefined) throw Object.assign(new Error(`executable not found: ${path}`), { name: 'SubprocessExecutableNotFoundError' })
      return found
    },
  }
  const candidates = ['zsh', 'bash', 'fish', 'pwsh', 'powershell', 'cmd']
  let out, error, resolved, resolveError
  try { out = await discoverShells(subprocess, scenario.configured, candidates, new AbortController().signal) } catch (e) { error = `${e.name}: ${e.message}` }
  try { resolved = await resolveShell(subprocess, scenario.configured, new AbortController().signal) } catch (e) { resolveError = `${e.name}: ${e.message}` }
  discovered.push({ ...scenario, configured: scenario.configured ?? null, out: out ?? null, error: error ?? null, resolved: resolved ?? null, resolveError: resolveError ?? null, calls })
}
writeFileSync(process.argv[2], JSON.stringify({ node: process.version, icu: process.versions.icu, unicode: process.versions.unicode, pages, finds, discovered }))
console.log(process.version, process.versions.unicode, pages.length, finds.length, discovered.length)
