import { parseProcStat } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/subprocess/subprocess-local/src/process-inspector.ts'
const tail = ' 0 0 0 0 0 0 0 0 0 0 0 0 0 0 4242'
for (const pgrp of ['1e2', '0x10', '0o17', '0b101', '+7', '-0', '12.0', '1.5', 'Infinity', '0x', '.5e1', '5.', '1e', '-0x10', '9007199254740991', '1E+2']) {
  const p = parseProcStat(`20 (x) S 1 ${pgrp} 9 0 -1` + tail)
  console.log(JSON.stringify([pgrp, p === undefined ? null : p.pgrp]))
}
