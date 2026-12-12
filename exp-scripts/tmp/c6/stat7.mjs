import { parseProcStat } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/subprocess/subprocess-local/src/process-inspector.ts'
const tail = ' 0 0 0 0 0 0 0 0 0 0 0 0 0 0 4242'
const rows = [
  '12 (sh) S 1 12 12 34816 12' + tail,
  '13 (a b) c)) Z 12 12 12 0 -1' + tail,
  '14 (x) x 12 77 12 0 -1' + tail,
  '15 (x) R 12 77 12 0 -1 0 0',
  '(x) R 12 77 12 0 -1' + tail,
  ' (x) R 12 77 12 0 -1' + tail,
  '16 (x) RR 12 77 12 0 -1' + tail,
  '17 (x) R 12 9007199254740992 12 0 -1' + tail,
  '18 (��) S 1 9 9 0 -1' + tail,
  '19 x) S 1 9 9 0 -1' + tail,
]
for (const row of rows) { const p = parseProcStat(row); console.log(JSON.stringify([row, p === undefined ? null : [p.pgrp, p.state]])) }
