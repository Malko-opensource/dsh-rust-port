const O='/Volumes/Backup/dsh-rust-port-checks/original-841f76d/';
const { default: z } = await import(O+'vendor/schemastery/lib/index.mjs');
const S = z.object({ a: z.number().step(1).min(1).max(3).default(3) })
for (const c of [{a:0.5},{a:3.5},{a:NaN},{a:Infinity},{a:null}]) {
  try { console.log(JSON.stringify(c), String(c.a), '=>', JSON.stringify(S(c))) } catch (e) { console.log(String(c.a), 'ERR', e.message) }
}
