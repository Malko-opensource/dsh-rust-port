import { parameterSchemaSpecToJsonSchema } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/core/tools/src/schema.ts'
const n = (t: string) => ({ oneOf: [{ type: t }, { type: 'null' }], description: 'D' })
console.log(JSON.stringify(parameterSchemaSpecToJsonSchema({
  command: { type: 'string', required: true, enum: ['view', 'create'], description: 'C' },
  file_text: n('string'), insert_line: n('integer'),
  view_range: { oneOf: [{ type: 'array', items: { type: 'integer' } }, { type: 'null' }], description: 'V' },
} as any)))
