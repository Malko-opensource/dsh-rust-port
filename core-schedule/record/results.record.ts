// Records Schedule tool results (model content text) from the pinned original.
import { writeFileSync } from 'node:fs'
import { it, vi } from 'vitest'
import { executeToolFixture } from '../../original-841f76d/packages/test-support/tool-testkit/src/index.ts'

import { agentFor, harness, mountToolSchedule } from '../../original-841f76d/packages/schedule/tool-schedule/tests/harness.ts'

it('records', async () => {
  vi.useFakeTimers(); vi.setSystemTime(new Date('2026-09-16T00:00:00.000Z'))
  const composedPreset = (_ctx: unknown) => 'research'
  const test = await harness({ onContext: ctx => ctx.provide('agentPresets', { composedPreset } as never) })
  const agent = agentFor(test.ctx, 'original', { cwd: '/work' })
  await mountToolSchedule(test.ctx, agent)
  const steps: unknown[] = []
  const ids: string[] = []
  const run = async (name: string, args: Record<string, unknown>) => {
    const result = await executeToolFixture(test.ctx, { callId: 'c' as never, signal: new AbortController().signal, name, arguments: args, agent })
    let text = result.content.map(block => block.type === 'text' ? block.text : '').join('')
    for (const [index, id] of ids.entries()) text = text.split(id).join(`<id${index}>`)
    const value = result.value as { id?: string, target?: { sessionId?: string } } | undefined
    if (name === 'schedule_create' && value?.id !== undefined) {
      ids.push(value.id)
      text = text.split(value.id).join(`<id${ids.length - 1}>`)
    }
    if (value?.target?.sessionId !== undefined && value.target.sessionId.startsWith('session-')) {
      text = text.split(value.target.sessionId).join('<session>')
    }
    const recordedArgs = typeof args.id === 'string' && ids.includes(args.id) ? { ...args, id: `<id${ids.indexOf(args.id)}>` } : args
    steps.push({ name, args: recordedArgs, isError: result.isError, text, error: result.error?.info ?? null })
  }
  const DAILY = 'DTSTART:20260916T010000Z\nRRULE:FREQ=DAILY'
  await run('schedule_create', { title: '  Queue check  ', prompt: ' Check the queue\n', rrule: DAILY, target: 'this_session' })
  await run('schedule_create', { title: 'Weekly', prompt: 'Report', rrule: 'DTSTART;TZID=Asia/Singapore:20260921T080000\nRRULE:FREQ=WEEKLY;BYDAY=MO', target: 'new_once' })
  await run('schedule_create', { title: 'Fresh', prompt: 'Report', rrule: DAILY, target: 'new' })
  await run('schedule_create', { title: ' ', prompt: 'p', rrule: DAILY, target: 'this_session' })
  await run('schedule_create', { title: 't', prompt: 'p', rrule: DAILY, target: 'session' })
  await run('schedule_create', { title: 't', prompt: 'p', rrule: DAILY })
  await run('schedule_list', {})
  await run('schedule_list', { limit: 1, offset: 1, active: true })
  await run('schedule_list', { limit: 0 })
  await run('schedule_list', { limit: 1.5 })
  await run('schedule_view', { id: 'missing' })
  vi.setSystemTime(new Date('2026-09-16T00:00:00.000Z'))
  await run('schedule_edit', { id: ids[0], action: 'update', title: 'Renamed', active: false, expectedUpdatedAt: '2026-09-16T00:00:00.000Z' })
  await run('schedule_edit', { id: ids[0], action: 'update', title: 'Stale', expectedUpdatedAt: '2026-09-16T00:00:00.000Z' })
  await run('schedule_edit', { id: ids[0], action: 'update', target: 'new' })
  await run('schedule_edit', { id: ids[0], action: 'delete', title: 'x' })
  await run('schedule_edit', { id: ids[0], action: 'update' })
  await run('schedule_view', { id: ids[0] })
  await run('schedule_edit', { id: ids[1], action: 'delete' })
  await run('schedule_edit', { id: ids[1], action: 'delete' })
  await run('schedule_list', { active: false })
  writeFileSync(new URL('./expected-results.json', import.meta.url), JSON.stringify(steps, null, 1) + '\n')
  await test.ctx.fiber.dispose()
})
