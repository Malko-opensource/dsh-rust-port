const { z } = await import('zod')
const s = z.object({ a: z.string().min(1) })
for (const a of [[], [1], {length: 0}, {length: 1}, {length: '0'}, {}, 5, true, null, {size: 0}, new Map(), {length: -1}, {length: 0.5}])
  console.log(JSON.stringify(a), JSON.stringify(s.safeParse({ a }).error?.issues.map(i => [i.code, i.origin, i.message])))
