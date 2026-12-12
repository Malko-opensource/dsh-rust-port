import { parseProcStat } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/subprocess/subprocess-local/src/process-inspector.ts'
const tail = ' 0 0 0 0 0 0 0 0 0 0 0 0 0 0 4242'
const rows = {
  astralGlued: '27 (x)\u{1F600}S 1 9 9 0 -1' + tail,
  astralSpaced: '28 (x)\u{1F600} S 1 9 9 0 -1' + tail,
  astralAlone: '29 (x)\u{1F600} 1 9 9 0 -1 0' + tail,
  bmpGlued: '30 (x)éS 1 9 9 0 -1' + tail,
}
for (const [k, row] of Object.entries(rows)) { const p = parseProcStat(row); console.log(JSON.stringify([k, p === undefined ? null : [p.pgrp, p.state.length]])) }
