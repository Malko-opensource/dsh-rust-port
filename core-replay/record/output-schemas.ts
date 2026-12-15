// Records the original's registered output schemas of `present` and `plugin_manager`:
// each package's apply() runs against a fake ctx whose tools.register keeps the
// definition; defineTool has already normalized output.schema
// (valueSchemaSpecToJsonSchema, packages/core/tools/src/schema.ts).
// Run from original-841f76d: ./node_modules/.bin/tsx ../core-replay/record/output-schemas.ts
import * as present from '../../original-841f76d/packages/deliverables/tool-present/src/index.ts'
import * as manager from '../../original-841f76d/packages/boot/plugin-manager/src/tools.ts'
const out: Record<string, unknown> = {}
const ctx = { on() {}, effect() {}, tools: { register(def: { name: string, output: { schema: never } }) { out[def.name] = def.output.schema } } }
present.apply(ctx as never, { maxFiles: 8 } as never)
manager.apply(ctx as never)
console.log(JSON.stringify(out))
