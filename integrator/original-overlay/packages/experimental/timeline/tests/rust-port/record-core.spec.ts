import { it } from 'vitest'
import { readFileSync, writeFileSync } from 'node:fs'
import { measureAll, patchTasks, prioritizedTasks, recordTaskHistory } from '../../src/tasks.ts'
import { taskReceipt } from '../../src/receipts.ts'
import { Checkpoint } from '../../src/checkpoint.ts'
import { parseSummary } from '../../src/prompt.ts'
import { editRequestSchema } from '../../src/protocol.ts'
import { createProjection, foldRecord } from '../../src/projection.ts'

const err = (f: () => unknown) => { try { return { ok: f() } } catch (e) { return { err: (e as Error).message } } }
const leaf = (id: string, extra: object = {}) => ({ id, title: `T ${id}`, ...extra })

it('records Timeline core decisions', () => {
  const out: Record<string, unknown[]> = { patch: [], measure: [], receipt: [], checkpoint: [], summary: [], edit: [], fold: [] }
  const base = patchTasks([], [leaf('a'), leaf('b', { parent: 'a', done: [1, 4], timeShare: 2 }), leaf('c', { parent: 'a' }), leaf('d', { done: [3, 3] })], 100, 50)
  const patchCases: [unknown[], unknown[], number, number, string?][] = [
    [[], [leaf('a')], 10, 5],
    [[], [], 10, 5],
    [[], [leaf('a'), leaf('b'), leaf('c')], 10, 2],
    [[], [{ id: 'x' }], 10, 5],
    [[], [leaf('a', { done: [2, 1] })], 10, 5],
    [[], [leaf('a'), leaf('a')], 10, 5],
    [[], [leaf('a', { parent: 'zz' })], 10, 5],
    [[], [leaf('a', { parent: 'b' }), leaf('b', { parent: 'a' })], 10, 5],
    [[], [leaf('a', { status: 'blocked' })], 10, 5],
    [[], [leaf('a', { status: 'blocked', note: 'waiting' })], 10, 5],
    [[], [leaf('a', { status: 'blocked' })], 10, 5, 'checkpoint'],
    [[], [leaf('a', { subtree: true })], 10, 5],
    [[], [leaf('a', { status: 'pending', done: [1, 2] })], 10, 5],
    [[], [leaf('a', { status: 'done', remaining: 5 })], 10, 5],
    [[], [leaf('a', { done: [1, 3], remaining: 60000 }), leaf('b', { done: [0, 2], timeShare: 0.5, mode: 'parallel' })], 10, 5],
    [base, [{ id: 'b', done: [2, 4] }], 200, 50],
    [base, [{ id: 'b', done: [2, 4], note: 'half' }], 200, 50],
    [base, [{ id: 'a', done: [1, 1], note: 'x' }], 200, 50],
    [base, [{ id: 'a', status: 'retired', subtree: true, note: 'drop' }], 200, 50],
    [base, [{ id: 'a', status: 'retired', note: 'drop' }], 200, 50],
    [base, [{ id: 'c', status: 'paused', note: 'later' }, { id: 'e', parent: 'c', title: 'child' }], 200, 50],
    [base, [{ id: 'b', title: '  spaced  ', details: 'evidence' }], 200, 50],
    [base, [{ id: 'z', title: 'z', timeShare: 0 }], 200, 50],
    [base, [{ id: 'z', title: '' }], 200, 50],
    [base, [{ id: 'q', title: 'q' }], 200, 4],
  ]
  for (const [prev, patches, at, limit, source] of patchCases) {
    const r = err(() => patchTasks(prev as never, patches as never, at, limit, (source ?? 'edit') as never))
    out.patch.push({ prev, patches, at, limit, checkpoint: source === 'checkpoint', ...r })
    if ('ok' in r) {
      const next = r.ok as never[]
      const history = recordTaskHistory(prev as never, next, at)
      const parts = measureAll(next, true)
      out.measure.push({ tasks: next, history, parts: [...parts.entries()], prioritized: prioritizedTasks([{ id: 't', tasks: next.map((task, i) => ({ ...task, priority: [null, 'P0', 'P2', 'P1'][i % 4] })) as never }]), across: prioritizedTasks([{ id: 'u', tasks: next.map((task, i) => ({ ...task, priority: ['P1', null, 'P0', 'P3'][i % 4] })) as never }, { id: 't', tasks: next.map((task, i) => ({ ...task, priority: [null, 'P0', 'P2', 'P1'][i % 4] })) as never }], 3) })
      out.receipt.push({ tree: { id: 'tree-1', title: 'Tree', description: '', tasks: prev, createdAt: 1 }, tasks: next, patches, at, receipt: err(() => taskReceipt({ id: 'tree-1', title: 'Tree', description: '', tasks: prev, createdAt: 1 } as never, next, patches as never, at)) })
    }
  }
  const sample = readFileSync(new URL('../checkpoint.timeline.json', import.meta.url), 'utf8')
  const texts = [
    sample,
    '{',
    '[]',
    JSON.stringify({ format: 'dsh-timeline-tree', version: 2, title: 'x', tasks: [] }),
    JSON.stringify({ format: 'dsh-timeline-tree', version: 1, title: ' ', tasks: [] }),
    JSON.stringify({ format: 'dsh-timeline-tree', version: 1, title: 'x', tasks: [{ id: 'a' }] }),
    JSON.stringify({ format: 'dsh-timeline-tree', version: 1, title: 'x', tasks: [{ id: 'a', title: 'A', extra: 1 }] }),
    JSON.stringify({ format: 'dsh-timeline-tree', version: 1, title: 'x', tasks: [{ id: 'a', title: 'A', status: 'active', done: [1, 2] }], discussions: [{ task: 'zz', text: 'hi' }] }),
    JSON.stringify({ format: 'dsh-timeline-tree', version: 1, title: 'x', elapsedMs: 5000, tasks: [{ id: 'a', title: 'A', status: 'active', done: [1, 2], weight: 2, priority: 'P1' }, { id: 'b', title: 'B', parent: 'a' }], discussions: [{ text: 'hi', createdAt: 5, reply: { text: 'ok' } }] }),
    JSON.stringify({ format: 'dsh-timeline-tree', version: 1, title: 'x', tasks: [{ id: 'a', title: 'A', parent: 'a' }] }),
    JSON.stringify({ format: 'dsh-timeline-tree', version: 1, title: 'Mixed', description: 'd', tasks: [
      { id: 'r', title: 'Root' },
      { id: 'a', title: 'A', parent: 'r', status: 'active', done: [1, 3], note: 'n' },
      { id: 'b', title: 'B', parent: 'r', status: 'paused', note: 'held' },
      { id: 'c', title: 'C', parent: 'r', status: 'blocked', note: 'waits', priority: 'P0' },
      { id: 'd', title: 'D', status: 'done', done: [2, 2] },
      { id: 'e', title: 'E', status: 'retired', note: 'gone' },
      { id: 'f', title: 'F', parent: 'e', status: 'retired', note: 'with it' },
    ], discussions: [{ task: 'a', text: 'on a', createdAt: 7 }, { text: 'tree note', createdAt: 8, reply: { text: 'r', createdAt: 9 } }] }),
    JSON.stringify({ format: 'dsh-timeline-tree', version: 1, title: 'All done', elapsedMs: 10, tasks: [{ id: 'a', title: 'A', status: 'done' }, { id: 'b', title: 'B', status: 'retired' }] }),
    JSON.stringify({ format: 'dsh-timeline-tree', version: 1, title: 'Two active', tasks: [{ id: 'a', title: 'A', status: 'active' }, { id: 'b', title: 'B', status: 'active', weight: 3 }, { id: 'c', title: 'C', status: 'pending', priority: 'P2' }] }),
  ]
  for (const text of texts) {
    const r = err(() => Checkpoint.fromString(text))
    if ('ok' in r) {
      const c = r.ok as Checkpoint
      const restored = c.restore('tree-restored', 1_000_000)
      out.checkpoint.push({ text, json: c.toJson(), string: c.toString(), restored: { tree: restored.tree, resume: restored.resume, notes: restored.annotations.map(({ id: _id, ...rest }) => rest) } })
    } else out.checkpoint.push({ text, err: r.err })
  }
  const summaries: [string, string | undefined][] = [
    ['{"progress":["Done the thing"],"uncertainties":[],"userActions":[]}', undefined],
    ['```json\n{"progress":["a"],"uncertainties":[],"userActions":[]}\n```', 'en'],
    ['{"progress":[],"uncertainties":[],"userActions":[]}', undefined],
    ['{"progress":["x\\ny"],"uncertainties":[],"userActions":[],"z":1}', undefined],
    ['{"progress":["' + '漢'.repeat(170) + '"],"uncertainties":[],"userActions":[]}', undefined],
    ['{"progress":["' + '漢'.repeat(170) + '"],"uncertainties":[],"userActions":[]}', 'ja'],
    ['{"progress":["  ok  ", "`code`"],"uncertainties":["a","b","c"]}', undefined],
  ]
  for (const [text, language] of summaries) {
    try { out.summary.push({ text, language: language ?? null, ok: parseSummary(text, language as never) }) } catch (e) {
      out.summary.push({ text, language: language ?? null, issues: (e as { issues?: { path: unknown[]; message: string }[] }).issues?.map(({ path, message }) => `${path.join('.')}: ${message}`).join('\n') ?? null })
    }
  }
  const edits = [
    { action: 'import', sessionId: 's', id: 'i', content: '{}' },
    { action: 'import', sessionId: 's', id: 'i', content: '{}', copy: true, continue: 'yes' },
    { action: 'remove', sessionId: 's', tree: 'tree-1', draft: true },
    { action: 'control', sessionId: 's', target: { kind: 'task', tree: 't', task: 'a' }, id: '123e4567-e89b-12d3-a456-426614174000', intent: 'pause', text: 'stop' },
    { action: 'control', sessionId: 's', target: { kind: 'report', report: 'r' }, id: 'x', intent: 'halt', text: '' },
    { action: 'delivery', sessionId: 's', id: '123e4567-e89b-12d3-a456-426614174000', delivery: 'sent' },
    { action: 'annotate', sessionId: 's', target: { kind: 'report', report: 'r' }, id: '123e4567-e89b-12d3-a456-426614174000', text: 'note' },
    { action: 'priority', sessionId: 's', tree: 't', task: 'a', priority: null },
    { action: 'priority', sessionId: 's', tree: 't', task: 'a', priority: 'P7', extra: 1 },
    { action: 'other' },
    'text',
  ]
  for (const e of edits) {
    const x = editRequestSchema.safeParse(e)
    out.edit.push({ input: e, ok: x.success ? x.data : null, err: x.success ? null : x.error.message })
  }
  // Fold a record sequence from a fresh state; each entry keeps the state after its record.
  const note = '123e4567-e89b-42d3-a456-426614174000'
  const ask = '123e4567-e89b-42d3-a456-426614174001'
  const tree = { id: 'tree-1', title: 'Tree', description: '', tasks: base, createdAt: 100 }
  const tree2 = { id: 'tree-2', title: 'Second', description: 'd', tasks: [base[0]], createdAt: 150 }
  const v = { version: 1, sessionId: 's' }
  const folds: [string, unknown][] = [
    ['plugin:timeline/tree', { ...v, callId: 'c1', tree }],
    ['plugin:timeline/tree', { ...v, callId: 'c1', tree: { ...tree, title: 'Again' } }],
    ['plugin:timeline/tree', { ...v, sessionId: 'other', callId: 'c9', tree }],
    ['plugin:timeline/select', { ...v, callId: 'c2', treeId: 'tree-1' }],
    ['plugin:timeline/annotation', { ...v, annotation: { id: note, target: { kind: 'task', tree: 'tree-1', task: 'b' }, text: 'Why?', createdAt: 200, reply: null } }],
    ['plugin:timeline/annotation', { ...v, annotation: { id: note, target: { kind: 'tree', tree: 'tree-1' }, text: 'Dup', createdAt: 201, reply: null } }],
    ['plugin:timeline/reply', { ...v, id: note, text: 'Because.', createdAt: 210 }],
    ['plugin:timeline/reply', { ...v, id: note, text: 'Other', createdAt: 211 }],
    ['plugin:timeline/priority', { ...v, treeId: 'tree-1', taskId: 'b', priority: 'P0', createdAt: 220 }],
    ['plugin:timeline/priority', { ...v, treeId: 'tree-1', taskId: 'b', priority: 'P9', createdAt: 221 }],
    ['plugin:timeline/priority', { ...v, treeId: 'tree-1', taskId: 'c', priority: 'P2', createdAt: 222 }],
    ['plugin:timeline/annotation', { ...v, annotation: { id: ask, target: { kind: 'task', tree: 'tree-1', task: 'c' }, text: 'Pause it', createdAt: 230, reply: null, control: { action: 'pause', delivery: 'sending', outcome: null } } }],
    ['plugin:timeline/delivery', { ...v, id: ask, delivery: 'accepted' }],
    ['plugin:timeline/import', { ...v, callId: 'c3', tree: tree2, annotations: [], prepared: true }],
    ['plugin:timeline/import-ready', { ...v, callId: 'c3' }],
    ['plugin:timeline/import-ready', { ...v, callId: 'c3' }],
    ['plugin:timeline/remove', { ...v, treeId: 'tree-1' }],
    ['plugin:timeline/remove', { ...v, treeId: 'tree-1' }],
    ['plugin:timeline/unknown', { ...v }],
    ['plugin:timeline/tree', { ...v, callId: 'c4', tree: { ...tree, id: 'tree-3', tasks: [] } }],
  ]
  let state = createProjection().init({ id: 's', createdAt: 0, isSeeded: false } as never, 0)
  out.fold.push({ init: state })
  for (const [type, data] of folds) {
    state = foldRecord(state, { type, data })
    out.fold.push({ type, data, state })
  }
  writeFileSync(`${process.env.OUT_DIR}/timeline_core.json`, JSON.stringify(out, null, 1))
})
