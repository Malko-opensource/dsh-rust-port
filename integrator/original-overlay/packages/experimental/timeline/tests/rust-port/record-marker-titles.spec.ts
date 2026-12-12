// Records the import digest of minimal checkpoints whose titles are a literal U+FDD0 U+F0000 and
// U+FFFD, plus a lone U+D800 escape (timeline core_tests.rs, Codex a4).
// Run: PROBE_OUT=<port>/runtime/src/experimental/timeline/test_frames/marker_titles.json \
//   node_modules/.bin/vitest run packages/experimental/timeline/tests/rust-port/record-marker-titles.spec.ts
import { createHash } from 'node:crypto'
import { writeFileSync } from 'node:fs'
import { it } from 'vitest'
import { Checkpoint } from '../../src/checkpoint.ts'

it('records marker-title digests', () => {
  const cases = ['﷐\u{F0000}', '�', '\uD800'].map((title) => {
    const text = JSON.stringify({ format: 'dsh-timeline-tree', version: 1, title, tasks: [{ id: 'a', title: 'A' }] })
    const canonical = JSON.stringify(Checkpoint.fromString(text).toJson())
    return { text, canonical, digest: createHash('sha256').update(canonical).digest('hex') }
  })
  writeFileSync(process.env.PROBE_OUT!, JSON.stringify({ node: process.version, cases }, null, 2) + '\n')
})
