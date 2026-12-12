import { renderReminder } from './lifted-reminder.ts'
const todos = [
  {content:'alpha task', status:'completed'}, {content:'beta "quoted"', status:'completed'},
  {content:'gamma 한글', status:'in_progress'}, {content:'delta', status:'pending'}, {content:'epsilon', status:'pending'},
]
const out = { full: renderReminder(todos, 100000) }
const full = out.full.length
out.cuts = []
for (const max of [full - 1, full - 20, full - 40, 200]) out.cuts.push({max, text: (() => { try { return renderReminder(todos, max) } catch (e) { return 'ERR ' + e.message } })()})
console.log(JSON.stringify(out))
