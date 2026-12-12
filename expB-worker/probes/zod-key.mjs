import { z } from 'zod'
const r = z.record(z.string().min(1), z.array(z.string().min(1))).safeParse({ '': ['a'], b: [''] })
console.log(JSON.stringify(r.error.issues))
console.log(r.error.message)
const s = z.record(z.enum(['x']), z.number()).safeParse({ y: 1 })
console.log(JSON.stringify(s.error.issues))
