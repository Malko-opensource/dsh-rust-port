import { it } from 'vitest'
import { writeFileSync } from 'node:fs'
import { Config, liveConfig } from '../../src/config.ts'

// Records the Timeline config loader's results: issues, or the resolved settings (uiLanguage en).
it('records Timeline config validation', () => {
  const inputs: unknown[] = [
    undefined, null, 42, 'x', [], {},
    { maxTasks: 0 }, { maxTasks: 1001 }, { maxTasks: 1.5 }, { maxTasks: '5' }, { maxTasks: null },
    { intervalMs: 59999 }, { intervalMs: 60000.5 }, { intervalMs: 3600000, rollupFactors: [2, 2] },
    { rollupFactors: [1] }, { rollupFactors: [2, 3, 4, 5, 6] }, { rollupFactors: 'x' }, { rollupFactors: [2, 'x'] },
    { rollupFactors: [10080, 10080] }, { rollupFactors: [] },
    { language: 'fr' }, { language: 'zh-CN' }, { language: 5 },
    { progressDecimals: 4 }, { progressDecimals: 1 }, { progressDecimals: '1' },
    { reportsEnabled: 'yes' }, { reportsEnabled: false, allowTodo: true },
    { taskPrompt: '' }, { summaryPrompt: '' }, { summaryPrompt: 'x'.repeat(20000) },
    { levelPrompts: ['a', 'b'] }, { levelPrompts: ['a', 'b', 'c', 'd', 'e', 'f'] }, { levelPrompts: [1] },
    { reportReasoningEffort: 'high' }, { reportReasoningEffort: 'x'.repeat(65) }, { reportReasoningEffort: null },
    { reportMaxTokens: 0, maxTasks: 0 }, { maxTasks: 0, reportMaxTokens: 0 }, { timeoutMs: -1, intervalMs: 1 },
    { reminderIterations: 9007199254740992 }, { maxConcurrent: 9, maxTrees: 0 }, { unknown: 1 },
    { rollupFactors: [null] }, { rollupFactors: [[2]] }, { levelPrompts: [null] }, { levelPrompts: 'a' },
    { language: null }, { language: { a: 1 } }, { progressDecimals: [1] }, { maxTasks: [5] }, { maxTasks: {} },
    { maxTasks: true }, { reportsEnabled: 1 }, { reportsEnabled: [true, [false, null], {}] }, { taskPrompt: 7 },
    { reminderIterations: 0.5 }, { intervalMs: 86400001.5 }, { allowTodo: null, segmentedProgress: 'no' },
    { reportReasoningEffort: 3 }, { levelPrompts: ['😀'.repeat(3)] }, { rollupFactors: [1.5, 2.5e0, 3] },
  ]
  const out = inputs.map(input => {
    const result = Config['~standard'].validate(input) as { issues?: { path?: unknown[]; message: string }[]; value?: unknown }
    if (result.issues) return { input: input === undefined ? '__undefined__' : input, issues: result.issues.map(i => ({ path: (i.path ?? []).map(p => typeof p === 'object' && p !== null && 'key' in p ? (p as { key: unknown }).key : p), message: i.message })) }
    const live = liveConfig(result.value as never, () => 'en-US')
    return { input: input === undefined ? '__undefined__' : input, value: JSON.parse(JSON.stringify({ ...live, summaryPrompt: live.summaryPrompt.length, taskPrompt: live.taskPrompt.length })) }
  })
  writeFileSync(`${process.env.OUT_DIR}/timeline_config.json`, JSON.stringify(out, null, 1))
})
