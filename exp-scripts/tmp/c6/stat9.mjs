import { parseProcStat } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/subprocess/subprocess-local/src/process-inspector.ts'
const tail = ' 0 0 0 0 0 0 0 0 0 0 0 0 0 0 4242'
const rows = {
  feff: '21 (x) S﻿1 9 9 0 -1' + tail,
  nel: '22 (x) S\u00851 9 9 0 -1' + tail,
  nbsp: '23 (x) S 1 9 9 0 -1' + tail,
  ideo: '24 (x) S　1 9 9 0 -1' + tail,
  afterFeff: '25 (x)﻿S 1 9 9 0 -1' + tail,
  lead: '﻿26 (x) S 1 9 9 0 -1' + tail,
}
for (const [k, row] of Object.entries(rows)) { const p = parseProcStat(row); console.log(JSON.stringify([k, p === undefined ? null : [p.pgrp, p.state]])) }
