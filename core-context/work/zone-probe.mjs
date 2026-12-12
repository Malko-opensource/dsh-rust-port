import { createTimestampFormatter, formatTimestamp } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/context/time-context/src/timestamp.ts'
const out = {}
for (const z of ['+08:00', '-0530', '+08', ':UTC', 'UTC', 'utc', 'Etc/UTC', 'Asia/Calcutta', 'asia/seoul', 'GMT', '+14:00', '+24:00', 'Nowhere/Zone', 'EST5EDT', 'Z']) {
  try { const f = createTimestampFormatter(z); const tz = f.resolvedOptions().timeZone; out[z] = { tz, text: formatTimestamp(Date.UTC(2026,0,2,3,4,5), f, tz) } } catch (e) { out[z] = { error: String(e) } }
}
console.log(JSON.stringify(out, null, 1))
