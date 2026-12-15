// Records the four Schedule tools' model-facing schemas, output schemas, cards and
// formatScheduleLocalTime values from the pinned original.
import { writeFileSync } from 'node:fs'
import { it, vi } from 'vitest'
import { formatScheduleLocalTime } from '../../original-841f76d/packages/schedule/schedule/src/index.ts'
import { agentFor, harness, mountToolSchedule } from '../../original-841f76d/packages/schedule/tool-schedule/tests/harness.ts'

const out: Record<string, unknown> = {}

it('records', async () => {
  vi.useFakeTimers(); vi.setSystemTime(new Date('2026-09-16T00:00:00.000Z'))
  for (const interval of [60, 90, 900, 3600, 61]) {
    const test = await harness({ config: { newSessionIntervalSeconds: interval } })
    const agent = agentFor(test.ctx, 'original')
    await mountToolSchedule(test.ctx, agent)
    const tools = test.ctx.tools.getAll(agent).map(schema => {
      const definition = test.ctx.tools.get(schema.name, agent)!
      return {
        schema,
        output: definition.output.schema,
        concurrencySafe: definition.isConcurrencySafe === undefined ? null : definition.isConcurrencySafe({}),
      }
    })
    out[`tools_${interval}`] = tools
    if (interval === 60) {
      const cards: unknown[] = []
      for (const [name, args] of [
        ['schedule_create', { title: 'Queue check', prompt: 'p', rrule: 'r', target: 'new' }],
        ['schedule_create', { title: 42 }],
        ['schedule_create', {}],
        ['schedule_list', {}],
        ['schedule_list', { limit: 'x' }],
        ['schedule_view', { id: 'task-1' }],
        ['schedule_view', {}],
        ['schedule_edit', { id: 'task-1', action: 'update' }],
        ['schedule_edit', { id: 'task-1', action: 'delete' }],
        ['schedule_edit', { id: 'task-1', action: 'other' }],
        ['schedule_edit', { id: 'task-1' }],
        ['schedule_edit', { id: 'task-1', action: 'delete', extra: 1 }],
      ] as const) {
        const card = test.ctx.tools.get(name, agent)?.presentCall?.(args)
        cards.push({ name, args, card: card === undefined ? null : card })
      }
      out.cards = cards
      const prompt = await test.ctx.systemPrompt.assemble({ scope: agent })
      out.section = prompt.sections.filter(section => section.name === 'tool:schedule')
    }
    await test.ctx.fiber.dispose()
  }
  const local: unknown[] = []
  const base = { id: 'x', title: 't', prompt: 'p', scheduledAt: '2026-09-16T01:00:00.000Z' }
  for (const [record, instant] of [
    [{ ...base, kind: 'rrule', rrule: 'DTSTART:20260916T010000Z\nRRULE:FREQ=DAILY' }, '2026-09-16T01:00:00.000Z'],
    [{ ...base, kind: 'rrule', rrule: 'DTSTART;TZID=Asia/Singapore:20260921T080000\nRRULE:FREQ=WEEKLY;BYDAY=MO' }, '2026-09-21T00:00:00.000Z'],
    [{ ...base, kind: 'rrule', rrule: 'DTSTART;TZID=America/New_York:20260921T080000\nRRULE:FREQ=WEEKLY;BYDAY=MO' }, '2026-12-21T13:00:00.999Z'],
    [{ ...base, kind: 'rrule', rrule: 'DTSTART;TZID=Asia/Kolkata:20260921T080000\nRRULE:FREQ=DAILY' }, '2026-09-21T02:30:00.000Z'],
    [{ ...base, kind: 'cron', expression: '0 1 * * *', timeZone: 'Europe/Berlin' }, '2026-07-01T23:00:00.500Z'],
    [{ ...base, kind: 'daily', time: '01:00:00.000', timeZone: 'Asia/Kathmandu' }, '2026-07-01T23:00:00.000Z'],
    [{ ...base, kind: 'weekly', time: '01:00:00.000', timeZone: 'Pacific/Chatham', weekdays: [3] }, '2026-07-01T23:00:00.000Z'],
    [{ ...base, kind: 'every', everySeconds: 60 }, '2026-07-01T23:00:59.999Z'],
    [{ ...base, kind: 'after', afterSeconds: 60 }, '2026-07-01T23:00:00.000Z'],
    [{ ...base, kind: 'at' }, '2026-07-01T23:00:00.000Z'],
    [{ ...base, kind: 'at' }, '+012026-07-01T23:00:00.000Z'],
    [{ ...base, kind: 'cron', expression: '0 1 * * *', timeZone: 'Africa/Monrovia' }, '1971-01-01T00:00:00.000Z'],
  ] as const) {
    local.push({ record, instant, local: formatScheduleLocalTime(record as never, instant) })
  }
  out.local = local
  writeFileSync(new URL('./expected-tools.json', import.meta.url), JSON.stringify(out, null, 1) + '\n')
})
