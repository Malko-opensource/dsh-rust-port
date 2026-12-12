import { validateJsonSchemaValue } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/core/tools/src/json-schema.ts'
const schema = {type:'object', additionalProperties:false, properties:{objective:{type:'string'}, status:{type:'string', enum:['a','b']}, list:{type:'array', items:{type:'integer'}}}, required:['objective']}
const out = []
for (const v of [{objective:'x'}, {status:'c', extra:1}, {objective: 1, list:[1, 1.5, 'x']}, 'nope']) {
  const r = []; try { const x = validateJsonSchemaValue(schema, v, ''); out.push({ret: x ?? null, r}) } catch (e) { out.push({err: e.message}) }
}
console.log(JSON.stringify(out))
