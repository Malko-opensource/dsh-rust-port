// Records a task history whose 400-unit details preview cuts a surrogate pair, its checkpoint
// export, the canonical digest and the default imported tree id (timeline core_tests.rs).
// Run: PROBE_OUT=<port>/runtime/src/experimental/timeline/test_frames/lone_history.json \
//   node_modules/.bin/vitest run packages/experimental/timeline/tests/rust-port/record-lone-history.spec.ts
import { createHash } from 'node:crypto'
import { writeFileSync } from 'node:fs'
import { it } from 'vitest'
import { Checkpoint } from '../../src/checkpoint.ts'
import { newId, treeId } from '../../src/records.ts'
import { patchTasks, recordTaskHistory } from '../../src/tasks.ts'

it('records a cut pair through history, export and import', () => {
  const details = `${'a'.repeat(399)}😀`
  const first = recordTaskHistory([], patchTasks([], [{ id: 'a', title: 'A' }], 1000, 500), 1000)
  const second = recordTaskHistory(first, patchTasks(first, [{ id: 'a', details }], 2000, 500), 2000)
  const tree = { id: 'tree-0000000000000001', title: 'T', description: '', tasks: second, createdAt: 0 }
  const text = Checkpoint.fromTree(tree as never, [], 3000, 's1').toString()
  const read = Checkpoint.fromString(text)
  const canonical = JSON.stringify(read.toJson())
  const digest = createHash('sha256').update(canonical).digest('hex')
  writeFileSync(process.env.PROBE_OUT!, JSON.stringify({
    details,
    preview: second[0]!.history.at(-1)!.details,
    text,
    canonical,
    digest,
    tree: treeId.parse(newId('tree', digest)),
  }, null, 2))
})
