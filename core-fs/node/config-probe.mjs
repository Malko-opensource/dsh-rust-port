const pkgs = {
  'tool-fs': '../../original-841f76d/packages/fs/tool-fs/lib/index.js',
  'tool-fs-search': '../../original-841f76d/packages/fs/tool-fs-search/lib/index.js',
  'fs-local': '../../original-841f76d/packages/fs/fs-local/lib/index.js',
  'str-replace': '../../original-841f76d/packages/fs/tool-str-replace-editor/lib/index.js',
  'observation': '../../original-841f76d/packages/fs/fs-observation-policy/lib/index.js',
}
const inputs = [42, 'x', [], true, null, undefined, {}, { read: 1, edit: 1 }, { edit: 1, read: 1 }, { readLimit: 'x', read: 1 }, { globMaxResults: 'x', grepMaxMatches: 'y' }]
const out = {}
for (const [name, path] of Object.entries(pkgs)) {
  let mod
  try { mod = await import(new URL(path, import.meta.url)) } catch (e) { out[name] = 'import failed: ' + e.message; continue }
  if (!mod.Config) { out[name] = 'no Config'; continue }
  out[name] = inputs.map(input => { try { const v = mod.Config(input); return { ok: JSON.stringify(v) } } catch (e) { return { err: e.message } } })
}
console.log(JSON.stringify(out, null, 1))
