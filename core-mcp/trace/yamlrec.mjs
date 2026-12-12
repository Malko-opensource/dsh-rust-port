import { Document, parseDocument, isMap, isScalar } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/yaml@2.9.0/node_modules/yaml/dist/index.js'
function mutable(text) { const d = text === undefined ? new Document({}) : parseDocument(text, { intAsBigInt: true }); d.setIn(['version'], 1); return d }
function del(d, section, key) { const map = d.get(section, true); if (isMap(map)) { const f = map.items[0]; if (f !== undefined && isScalar(f.key) && f.key.value === key) map.commentBefore = null } d.deleteIn([section, key]) }
const ref = (t, k, v) => { const d = mutable(t); if (v === undefined) del(d, 'refs', k); else d.setIn(['refs', k], v); return d.toString() }
const rec = (t, k, r) => { const d = mutable(t); if (r === undefined) del(d, 'records', k); else d.setIn(['records', k], r); return d.toString() }
const base = '# credentials\nversion: 1\nrefs:\n  # first note\n  A: old\n  B: b # tail\nother: 2\n'
const cases = {
  fresh: ref(undefined, 'A', 'v'),
  quoted: ['sk-abc:def', '#x', 'yes', '123', 'a b', ' lead', 'x"y', "it's", 'line\nbreak', 'null', '~', '-x', 'é'].map(v => ref(undefined, 'K', v)),
  update: ref(base, 'A', 'new'),
  unsetFirst: ref(base, 'A', undefined),
  unsetSecond: ref(base, 'B', undefined),
  add: ref(base, 'C', 'c'),
  noVersion: ref('refs:\n  A: a\n', 'B', 'b'),
  recordFresh: rec(undefined, 'llm-x/openai', { kind: 'api-key', key: 'k', env: { X: '1' } }),
  grant: rec(base, 'mcp-client/srv', { kind: 'grant', payload: { token: 't', n: 1, f: 1.5, ok: true, z: null, nested: { a: [1, 'two', { b: [] }], e: {} } } }),
  recordDelete: rec('version: 1\nrecords:\n  # r\n  a-b/c: { kind: grant, payload: 1 }\n  d-e/f:\n    kind: api-key\n', 'a-b/c', undefined),
  emptyComment: ref('# only a comment\n', 'A', 'v'),
}
console.log(JSON.stringify(cases, null, 1))
