import { it } from 'vitest'
import { writeFileSync } from 'node:fs'
import * as r from '../../src/records.ts'
import { editRequestSchema } from '../../src/protocol.ts'
import { z } from 'zod'
it('probe', () => {
  const out: unknown[] = []
  const p = (name: string, s: z.ZodType, v: unknown) => { const x = s.safeParse(v); out.push({ name, v, ok: x.success, issues: x.success ? x.data : x.error.issues, msg: x.success ? null : x.error.message }) }
  p('annId', r.annotationId, 'x')
  p('annId-num', r.annotationId, 5)
  p('target', r.annotationTargetSchema, { kind: 'zzz' })
  p('target-nokind', r.annotationTargetSchema, {})
  p('target-str', r.annotationTargetSchema, 'x')
  p('target-task', r.annotationTargetSchema, { kind: 'task', tree: 't' })
  p('enum', z.enum(r.statuses), 'x')
  p('prio', r.prioritySchema, 'P9')
  p('tuple', z.tuple([z.number().nonnegative(), z.number().positive()]), [1])
  p('tuple3', z.tuple([z.number().nonnegative(), z.number().positive()]), [1, 2, 3])
  p('tuplebad', z.tuple([z.number().nonnegative(), z.number().positive()]), [-1, 0])
  p('patcharr', r.patchSchema.array().min(1).max(3), [])
  p('patcharr2', r.patchSchema.array(), [{ id: 'a', foo: 1, bar: 2, title: '' }])
  p('task-notitle', r.taskSchema, { id: 'a', parent: null, description: '', status: 'pending', done: [0, 1], timeShare: 1, remaining: null, mode: 'serial', note: '', details: '', priority: null, history: [], createdAt: 0, updatedAt: 0 })
  p('int', z.number().int().min(1).max(5), 1.5)
  p('int-big', z.number().int().min(1).max(5), 9)
  p('str-num', z.string(), 5)
  p('literal', z.literal('dsh'), 'x')
  p('literal1', z.literal(1), 2)
  p('edit', editRequestSchema, { action: 'nope' })
  p('edit2', editRequestSchema, { action: 'remove', sessionId: '', tree: 'x' })
  p('ann', r.annotationSchema, { id: '123e4567-e89b-12d3-a456-426614174000', target: { kind: 'report', report: 'r' }, text: 'x', createdAt: 1, reply: null, control: { action: 'pause', delivery: 'sending', outcome: null } })
  p('ts', r.timestampSchema, 9e15)
  p('ts-nan', r.timestampSchema, Number.NaN)
  p('ts-inf', z.number(), Infinity)
  p('json', z.json(), { a: [1, null] })
  p('receipt', r.taskReceiptSchema, { version: 1, tree: 't', title: 'x', branch: null, at: 0, previousAt: null, before: 0, after: 0, total: 0, tasks: [] })
  p('report', r.reportSchema, { id: 'r', level: 0, start: 0, end: 10, policy: '', children: [], source: 'model', toolCount: 0, covered: 0, contextSeq: 0, ranges: [[5, 20]], summary: { progress: ['a'], uncertainties: [], userActions: [] } })
  p('trim', z.string().trim().min(1).max(3), '  ab  ')
  p('trimfail', z.string().trim().min(1).max(3), '   ')
  p('undefobj', r.treeSchema, undefined)
  writeFileSync(process.env.OUT ?? '/tmp/probe.json', JSON.stringify(out, null, 1))
})
