import { z } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/zod@4.6.6/node_modules/zod/index.js'
const s = z.iso.datetime({ offset: true })
console.log(String(s._zod.pattern ?? s._zod.def.pattern ?? ''))
for (const v of ['2026-02-31T00:00:00Z','2026-01-01T00:00Z','2026-01-01T00:00:00','2026-01-01T00:00:00.123+09:00','2026-01-01T00:00:00+0900','2026-01-01T24:00:00Z','2026-13-01T00:00:00Z','2026-01-01t00:00:00z','2024-02-29T00:00:00Z','2023-02-29T00:00:00Z','2026-01-01T00:00:60Z','2026-01-01 00:00:00Z']) console.log(JSON.stringify(v), s.safeParse(v).success)
