// Records how Node resolves the host zone for set, invalid and unset TZ values.
// Each case runs in a fresh node process so ICU detects the zone from that environment.
import { execFileSync } from 'node:child_process'
import { realpathSync } from 'node:fs'

const probe = `
const texts = ['2026-01-15T12:00:00', '2026-07-15T12:00:00', 'Jan 15 2026 12:00', 'Jul 15 2026 12:00']
process.stdout.write(JSON.stringify({
  zone: Intl.DateTimeFormat().resolvedOptions().timeZone ?? null,
  parsed: texts.map(text => [text, Date.parse(text)]),
}))`
const values = [
  null, '', 'America/New_York', ':Europe/Paris', 'posix/Asia/Tokyo', 'right/Asia/Tokyo', 'Asia/Seoul',
  'Invalid/Zone', 'Nowhere', 'UTC+3', 'GMT+5', 'ABC-4:30', 'EST5EDT', 'EST', 'HST', 'JST', 'PST', 'ECT',
  'CST6CDT5,J129,J131/19:30', '<+05>-5', 'Etc/GMT-3', 'UTC', 'GB', 'Europe/Berlin',
  // Codex a4: a zone file path (with or without the colon) is no ICU ID, so ICU keeps the C
  // library's standard offset for it.
  ':/usr/share/zoneinfo/America/New_York', '/usr/share/zoneinfo/America/New_York',
  '/usr/share/zoneinfo/Europe/Berlin', ':/usr/share/zoneinfo/Nowhere/Zone', '/usr/share/zoneinfo/EST5EDT',
  // Codex a5: a standard offset that is not a whole hour.
  ':/usr/share/zoneinfo/Australia/Lord_Howe', '/usr/share/zoneinfo/Asia/Kolkata',
]
const cases = values.map((tz) => {
  const env = { ...process.env }
  if (tz === null) delete env.TZ
  else env.TZ = tz
  return { tz, ...JSON.parse(execFileSync(process.execPath, ['-e', probe], { env, encoding: 'utf8' })) }
})
process.stdout.write(JSON.stringify({
  node: process.version,
  localtime: realpathSync('/etc/localtime'),
  cases,
}, null, 2) + '\n')
