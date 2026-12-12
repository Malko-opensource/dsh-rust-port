// Record Node's Date.parse over a broad input set, per time zone, for liveshare_protocol/js_date.rs.
// Usage: node js-date-record.mjs <out.json>
import { spawnSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
if (process.env.CHILD) {
  const inputs = JSON.parse(readFileSync(process.env.INPUTS, 'utf8'))
  writeFileSync(process.env.CHILD, JSON.stringify(inputs.map(t => { const v = Date.parse(t); return [t, Number.isNaN(v) ? null : v] })))
  process.exit(0)
}
const fixed = [
  '', 'x', '1', '2', '12', '13', '31', '32', '49', '50', '99', '100', '2026', '0001', '+002026', '-000000', '-000001-01-01', '+275760-09-13', '+275760-09-13T00:00:00.000Z', '+275760-09-13T00:00:00.001Z', '-271821-04-20', '-271821-04-20T00:00:00Z', '-271821-04-19T23:59:59.999Z',
  '2026-10', '2026-13', '2026-00', '2026-10-09', '2026-10-32', '2026-02-30', '2026-10-9', '2026-1-09',
  '2026-10-09T00:00:00Z', '2026-10-09t00:00:00z', '2026-10-09T24:00:00Z', '2026-10-09T24:00:01Z', '2026-10-09T24:01Z', '2026-10-09T23:60:00Z', '2026-10-09T23:59:60Z', '2026-10-09T00Z', '2026-10-09T00:00Z', '2026-10-09T00:00:00.Z', '2026-10-09T00:00:00.1Z', '2026-10-09T00:00:00.12Z', '2026-10-09T00:00:00.1234567Z', '2026-10-09T00:00:00.0001234567891Z', '2026-10-09T00:00:00ZZ', '2026-10-09T00:00:00+01:00', '2026-10-09T00:00:00+0100', '2026-10-09T00:00:00-0130', '2026-10-09T00:00:00+24:00', '2026-10-09T00:00:00+23:59', '2026-10-09T00:00:00+2400', '2026-10-09T00:00:00+01', '2026-10-09T00:00:00', '2026-10-09T00:00', '2026-10-09T10:20:30.456',
  '2026-03-29T02:30:00', '2026-03-29T01:59:59', '2026-03-29T03:00:00', '2026-10-25T02:30:00', '2026-10-25T01:30:00', '2026-10-25T03:30:00', '2026-03-08T02:30:00', '2026-11-01T01:30:00', '1970-01-01T00:00:00', '1900-01-01T00:00:00', '1800-06-01T12:00:00', '2100-07-01T12:00:00', '2500-07-01T12:00:00',
  '2026/01/01', '2026/1/1', '2026/10/09', '10/09/2026', '1/2/3', '01/02/03', '1/2/99', '1/2/50', '1/2/49', '13/1/2026', '2026/13/01', '2026-10-09 00:00', '2026-10-09 00:00:00', '2026-10-09 00:00:00.123', '2026-10-09 00:00:00Z', '2026-10-09 00:00:00 GMT', '2026-10-09 00:00:00 UTC+2', '2026-10-09 00:00:00 +0200', '2026-10-09 10:00 PM', '2026-10-09 10:00 AM', '2026-10-09 12:00 AM', '2026-10-09 12:00 PM', '2026-10-09 13:00 PM', '2026-10-09 24:00', '2026-10-09 24:00:01', '2026-10-09 25:00',
  'Oct 9 2026', 'Oct 9, 2026', 'October 9, 2026', '9 Oct 2026', 'Oct 2026', 'Oct', 'Oct 9', '2026 Oct 9', 'Fri Oct 09 2026 10:00:00 GMT+0200 (Central European Summer Time)', 'Fri, 09 Oct 2026 10:00:00 GMT', 'Fri, 09 Oct 2026 10:00:00 EST', 'Fri, 09 Oct 2026 10:00:00 PDT', 'Thu, 01 Jan 1970 00:00:00 GMT', 'Thu, 01 Jan 1970 00:00:00 GMT-0800', 'Thu, 01 Jan 1970 00:00:00 GMT+8', 'Thu, 01 Jan 1970 00:00:00 GMT+08:30', 'Thu, 01 Jan 1970 00:00:00 GMT+123', 'Thu, 01 Jan 1970 00:00:00 GMT+12345', 'Jan 1 2026 00:00 GMT+300000:00', 'Jan 1 2026 00:00 GMT+30000:00', 'Jan 1 2026 00:00 GMT+600000:00', 'Jan 1 2026 00:00 GMT+596523:00', 'Jan 1 2026 00:00 GMT+596524:00', 'Jan 1 2026 00:00 GMT+',
  'Sept 9 2026', 'Septembre 9 2026', 'janvier 9 2026', 'foo 2026-10-09', 'foo2026', '2026 foo', 'T10:00', '2026T10:00', '2026-10-09T10:00 extra', '(comment) Oct 9 2026', 'Oct 9 2026 (comment)', 'Oct 9 (2026)', 'Oct 9 2026)', '(Oct 9 2026', '  2026-10-09  ', '\t2026-10-09', '2026-10-09\n', '2026 10 09', '2026 10 09', '2026–10–09',
  '10:00', '10:00 2026-10-09', 'Oct 9 2026 10:00:00.5', 'Oct 9 2026 10:00:00.', 'Oct 9 2026 10::', 'Oct 9 2026 10:00:00:00', 'Oct 9 2026 10.30', 'Oct 9 2026 10:30.15', 'Oct 9 2026 10:30:15.1234', 'Oct 9 2026 10:30:15 Z', 'Oct 9 2026 10:30:15Z', 'Oct 9 2026 10:30:15x', 'Oct 9 2026 10:30:15 x', 'Oct 9 2026 10:30:15 +', 'Oct 9 2026 10:30:15 -1', 'Oct 9 2026 z', 'z Oct 9 2026', 'gmt 2026', 'Oct 9 2026 -', '-1', '+1', '-2026', '1e3', '0x10', '1.5', '2026.10.09', '9.10.2026', '123456789', '1234567890', '00000000002026-01-01', '2026-0001-01', '2026 1 1 1', '1 2 3 4', 'Oct Nov 9 2026', '9 9 Oct', 'am 10:00 Oct 9 2026', 'Oct 9 2026 pm', '2026-10-09T10:00:00.000+01:00x', '２０２６-10-09',
]
// Deterministic token soup for the legacy grammar.
let seed = 42
const rand = n => { seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff; return seed % n }
const parts = ['2026', '10', '9', '09', '1', '31', '0', '99', '1970', 'Oct', 'jan', 'December', 'GMT', 'UTC', 'Z', 'PST', 'am', 'PM', 'T', 'x', ':', ':', '-', '+', '.', '/', ',', ' ', ' ', ' ', '(', ')', '12', '30', '59', '60', '24', '123', '1234', '+0200', '-05:00']
const soup = []
for (let i = 0; i < 3000; i++) {
  const n = 1 + rand(8)
  let s = ''
  for (let j = 0; j < n; j++) s += parts[rand(parts.length)]
  soup.push(s)
}
const inputs = [...new Set([...fixed, ...soup])]
const out = {}
writeFileSync(process.argv[2] + '.in', JSON.stringify(inputs))
for (const tz of ['UTC', 'Europe/Berlin', 'Asia/Seoul', 'America/New_York']) {
  const r = spawnSync(process.execPath, [new URL(import.meta.url).pathname], { env: { ...process.env, CHILD: process.argv[2] + '.part', TZ: tz, INPUTS: process.argv[2] + '.in' }, encoding: 'utf8', maxBuffer: 1 << 26 })
  if (r.status !== 0) throw new Error(r.stderr)
  out[tz] = JSON.parse(readFileSync(process.argv[2] + '.part', 'utf8'))
}
writeFileSync(process.argv[2], JSON.stringify(out))
console.log(inputs.length, 'inputs x', Object.keys(out).length, 'zones', process.version)
