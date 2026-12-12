const local = await import(new URL('../../original-841f76d/packages/fs/fs-local/lib/index.js', import.meta.url))
const sr = await import(new URL('../../original-841f76d/packages/fs/tool-str-replace-editor/lib/index.js', import.meta.url))
const sb = await import(new URL('../../original-841f76d/packages/fs/fs-sandbox/lib/index.js', import.meta.url))
const ts = await import(new URL('../../original-841f76d/packages/fs/tool-fs-search/lib/index.js', import.meta.url))
const L = local.LocalFileSystem?.Config ?? local.default?.Config
const S = sb.SandboxedFileSystem?.Config ?? sb.default?.Config
const run = (C, x) => { try { return { ok: C(x) } } catch (e) { return { err: e.message } } }
const out = {
  local: [42, [], 'x', null, { cwd: 5, diffBasisMaxBytes: 'x' }, { diffBasisMaxBytes: 'x', cwd: 5 }].map(x => run(L, x)),
  sandbox: S ? [42, { cwd: 5 }].map(x => run(S, x)) : 'no Config',
  sr: [{ description: 5, maxOutputChars: 'x' }, { maxOutputChars: 'x', description: 5 }].map(x => run(sr.Config, x)),
  ts: [{ sampleOverCapGlobResults: 1, globMaxResults: 'x' }, { globMaxResults: 'x', grepMaxMatches: 'y', sampleOverCapGlobResults: true }, { timeoutMs: 'x', sampleOverCapGlobResults: true, graceMs: 'y' }].map(x => run(ts.Config, x)),
  localKeys: Object.keys(local), sbKeys: Object.keys(sb),
}
console.log(JSON.stringify(out, (k, v) => typeof v === 'string' && v.length > 80 ? v.slice(0, 80) : v, 1))
