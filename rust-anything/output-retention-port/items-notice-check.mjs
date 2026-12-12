// Compares the product's ItemRetainer and formatRetentionNotice (through src/probe.rs) with the
// pinned original. Items are JSON values; recovery is n => `R(${JSON.stringify(n)})`, so the
// argument the original passes to it is part of the compared text.
import { createRequire } from 'node:module'
import { isDeepStrictEqual } from 'node:util'
import { ItemRetainer, formatRetentionNotice } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/util/output-retention/src/index.ts'
const native = createRequire(import.meta.url)('./index_rs.node')
let total = 0, failed = 0
const check = (label, expected, got) => {
  total++
  if (!isDeepStrictEqual(expected, got)) { failed++; console.log('MISMATCH', label, JSON.stringify(expected), JSON.stringify(got)) }
}
const items = [1, 'two', { three: [3] }, null, true, 'six', 7.5, [], {}, 'ten']
const scripts = [[], ['finish'], items.map(i => ['push', i]).concat([['finish']]),
  [['push', 'a'], ['finish'], ['push', 'b'], ['push', 'c'], ['finish'], ['push', 'd'], ['finish']]]
for (const maxItems of [0, 1, 2, 3, 10, 2 ** 53, -1, 1.5, NaN, Infinity]) for (const script of scripts) {
  let expected
  try {
    const r = new ItemRetainer({ kind: 'head', maxItems })
    expected = script.map(([op, item]) => JSON.parse(JSON.stringify(op === 'push' ? r.push(item) : r.finish())))
  } catch (e) { expected = { error: e.message } }
  check(`ItemRetainer(${maxItems}) ${JSON.stringify(script)}`, expected, JSON.parse(native.itemRetainerProbe(maxItems, JSON.stringify(script))))
}
const omits = [{ kind: 'none' }, { kind: 'unknown' }, { kind: 'exact', count: 0 }, { kind: 'exact', count: 3 },
  { kind: 'exact', count: 1e21 }, { kind: 'exact', count: 0.5 }, { kind: 'exact', count: -0 }]
for (const omitted of omits) for (const unit of ['items', 'bytes', 'chars', 'lines']) for (const extra of [{}, { kept: 2, limit: 5 }]) {
  const notice = { omitted, unit, ...extra }
  const recovery = n => `R(${JSON.stringify(n)})`
  check(`notice ${JSON.stringify(notice)}`, formatRetentionNotice(notice, recovery), native.formatRetentionNoticeProbe(JSON.stringify(notice)))
  check(`notice empty recovery ${JSON.stringify(notice)}`, formatRetentionNotice(notice, () => ''),
    native.formatRetentionNoticeProbe(JSON.stringify(notice), ''))
  check(`notice fixed recovery ${JSON.stringify(notice)}`, formatRetentionNotice(notice, () => 'Narrow the pattern.'),
    native.formatRetentionNoticeProbe(JSON.stringify(notice), 'Narrow the pattern.'))
}
console.log(`${total - failed}/${total} ItemRetainer / formatRetentionNotice probes match`)
if (failed > 0 || total === 0) process.exitCode = 1
