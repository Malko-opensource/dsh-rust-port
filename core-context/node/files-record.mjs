// Records the original baseline discovery over fixture trees (host reads, explicit homes).
import { writeFileSync, mkdirSync, rmSync, symlinkSync } from 'node:fs'
import { join, dirname } from 'node:path'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const A=FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/context/agent-instructions/src/';
const F = await import(A+'files.ts')
const W = FACTORY+'/dsh-rust-port-checks/core-context/work/instr-fixture'
const base = {
  'repo/.git/': null, 'repo/AGENTS.md': 'root rules', 'repo/CLAUDE.md': 'claude rules', 'repo/AGENTS.local.md': 'local rules',
  'repo/pkg/AGENTS.md': 'pkg rules', 'repo/pkg/app/': null, 'home/AGENTS.md': 'home rules', 'agents/AGENTS.md': 'shared rules',
}
const cases = [
  { name: 'full', tree: base, cwd: 'repo/pkg/app' },
  { name: 'dedupTrim', tree: { ...base, 'repo/CLAUDE.md': '  root rules\n', 'agents/AGENTS.md': 'home rules\n' }, cwd: 'repo/pkg/app' },
  { name: 'dirCandidate', tree: { ...base, 'repo/pkg/CLAUDE.md/': null }, cwd: 'repo/pkg/app' },
  { name: 'gitFile', tree: { ...base, 'repo/pkg/.git': 'gitdir: x' }, cwd: 'repo/pkg/app' },
  { name: 'noMarker', tree: { 'repo/AGENTS.md': 'root', 'repo/sub/AGENTS.md': 'sub' }, cwd: 'repo/sub' },
  { name: 'sourceCap', tree: { ...base, 'repo/pkg/AGENTS.md': 'x'.repeat(200) }, cwd: 'repo/pkg/app', config: { maxSourceBytes: 100 } },
  { name: 'symlink', tree: { ...base, 'repo/pkg/target.md': 'linked rules', 'repo/pkg/AGENTS.md': { symlink: 'target.md' } }, cwd: 'repo/pkg' },
  { name: 'brokenLink', tree: { ...base, 'repo/pkg/AGENTS.md': { symlink: 'missing.md' } }, cwd: 'repo/pkg' },
  { name: 'agentsGlobalDir', tree: { ...base, 'repo/agents-global/AGENTS.md': 'escaped' }, cwd: 'repo/agents-global' },
  { name: 'candidatesOrder', tree: base, cwd: 'repo', config: { instructionFileCandidates: ['CLAUDE.md', 'AGENTS.md'] } },
  { name: 'candidatesInvalid', tree: base, cwd: 'repo', config: { instructionFileCandidates: ['../AGENTS.md', 'pkg/AGENTS.md', '.', 'AGENTS.md'], localInstructionFileCandidates: [] } },
  { name: 'homeIsRoot', tree: base, cwd: 'repo/pkg', homes: ['repo', 'agents'] },
  { name: 'budget', tree: { ...base, 'repo/AGENTS.md': 'root '.repeat(80) }, cwd: 'repo/pkg/app', config: { maxBytes: 420 } },
  { name: 'empty', tree: { 'repo/.git/': null }, cwd: 'repo' },
  { name: 'emptyReplace', tree: { 'repo/.git/': null }, cwd: 'repo', replace: true },
  { name: 'customMarker', tree: { ...base, 'repo/pkg/package.json': '{}' }, cwd: 'repo/pkg/app', config: { projectRootMarkers: ['package.json'] } },
  { name: 'invalidUtf8', tree: { ...base, 'repo/pkg/AGENTS.md': { bytes: [0x61, 0xff, 0x62, 0xc3] } }, cwd: 'repo/pkg' },
]
export function build(root, tree) {
  rmSync(root, { recursive: true, force: true })
  for (const [rel, value] of Object.entries(tree)) {
    const path = join(root, rel)
    if (value === null) { mkdirSync(path, { recursive: true }); continue }
    mkdirSync(dirname(path), { recursive: true })
    if (typeof value === 'string') writeFileSync(path, value)
    else if (value.symlink) symlinkSync(value.symlink, path)
    else writeFileSync(path, Buffer.from(value.bytes))
  }
}
const out = []
for (const c of cases) {
  const root = join(W, c.name)
  build(root, c.tree)
  const [dshHome, agentsHome] = (c.homes ?? ['home', 'agents']).map(h => join(root, h))
  const options = { cwd: join(root, c.cwd), dshHome, agentsHome, maxBytes: 65536, ...c.config, ...(c.replace ? { replacePreviousBaseline: true } : {}) }
  const set = await F.loadBaselineInstructionSet(options)
  const rel = (p) => p.startsWith(root) ? p.slice(root.length + 1) : p
  out.push({ ...c, result: set === undefined ? null : {
    text: set.rendered.text, omitted: set.rendered.omitted.map(x => x.displayPath), truncated: set.rendered.truncated,
    observed: set.observed.map(x => [rel(x.absolutePath), x.displayPath, x.content]), deduped: set.deduped.map(x => x.displayPath), included: set.included.map(x => x.displayPath) },
    root: (await F.findProjectRoot(join(root, c.cwd), c.config?.projectRootMarkers ?? ['.git'])).slice(root.length + 1) })
}
rmSync(W, { recursive: true, force: true })
writeFileSync('../runtime/src/plugins/context/testdata/instructions-files.json', JSON.stringify(out, null, 1))
console.log(out.length, out.map(o => o.name + ':' + (o.result ? o.result.included.length : 'none')).join(' '))
