// Typed-domain inputs for forge/src/schedule.ts.
const out = []
const nums = [0, 1, 2, 3, 7, 1000, 15000, 60000, 600000, 2147483647, { $num: '-0' }, { $num: 'Infinity' }, 0.5]
const states = ['open', 'closed', 'merged']
const merges = ['mergeable', 'conflicting', 'unknown']
const rollups = ['pending', 'success', 'failure', 'none']
const iv = [
  { activeIntervalMs: 1000, idleIntervalMs: 4000, maxBackoffMs: 16000 },
  { activeIntervalMs: 15000, idleIntervalMs: 60000, maxBackoffMs: 600000 },
  { activeIntervalMs: 3, idleIntervalMs: 7, maxBackoffMs: 3 },
  { activeIntervalMs: { $num: '-0' }, idleIntervalMs: { $num: '-0' }, maxBackoffMs: 0 },
]
for (const state of states) for (const mergeability of merges) for (const checksRollup of rollups) for (const intervals of iv) for (const u of [true, false])
  out.push({ fn: 'nextPollDelay', args: [{ state, mergeability, checksRollup }, intervals, u] })
for (const f of [0, 1, 2, 3, 4, 5, 10, 20, 30, 52, 53, 1024, 1025, -1, 0.5, { $num: 'NaN' }, { $num: 'Infinity' }])
  for (const intervals of iv) out.push({ fn: 'backoffDelay', args: [f, intervals] })
for (const n of nums) out.push({ fn: 'backoffDelay', args: [2, { activeIntervalMs: n, idleIntervalMs: 1, maxBackoffMs: n }] })
console.log(out.map(x => JSON.stringify(x)).join('\n'))
