// Records the original's renderToolsSdk / jsonSchemaToTs outputs for the Rust port's tests.
import { renderToolsSdk, jsonSchemaToTs } from '../../original-841f76d/packages/core/tool-registry-ptc/src/ts-types.ts'
import { parameterSchemaSpecToJsonSchema } from '../../original-841f76d/packages/core/tools/src/index.ts'
const bash = { name: 'bash', description: 'Run a shell command.', parameters: parameterSchemaSpecToJsonSchema({ command: { type: 'string', required: true }, description: { type: 'string', required: true } }), output: { type: 'object', additionalProperties: false, properties: { exitCode: { type: 'integer' } }, required: ['exitCode'] } }
const exotic = { name: 'my-mcp.tool', description: 'Exotic name.', parameters: parameterSchemaSpecToJsonSchema({}), output: { type: 'array', items: { type: 'string' } } }
const image = { name: 'read_image', description: '  multi\n line  */ doc ', parameters: { type: 'object', properties: { path: { type: 'string', description: 'p' }, mode: { oneOf: [{ type: 'string', enum: ['a'] }, { type: 'array', items: { oneOf: [{ type: 'number' }, { type: 'null' }] } }] } }, required: ['path'] }, output: { type: 'string' } }
const cua = { name: 'cua', description: '', parameters: { type: 'object', additionalProperties: false, properties: {} }, output: {} }
const schemas = [
  { type: 'object', properties: { a: { type: 'array', items: { type: 'object', properties: { b: { type: 'integer', const: 3 } }, required: ['b'], additionalProperties: false } } } },
  { oneOf: [] }, { type: 'object', properties: { weird: 42 } }, { type: 'string', enum: [1, 2] },
  parameterSchemaSpecToJsonSchema({ path: { type: 'string', required: true, description: 'Absolute file path' }, limit: { type: 'number' }, opts: { type: 'object', additionalProperties: true, properties: { deep: { type: 'boolean', required: true } } } }),
]
const out = {
  sdk: [
    { schemas: [exotic, bash], format: 'function-body', text: renderToolsSdk([exotic, bash] as never) },
    { schemas: [bash, image, cua], format: 'scoped-repl', text: renderToolsSdk([bash, image, cua] as never, 'scoped-repl') },
    { schemas: [], format: 'function-body', text: renderToolsSdk([]) },
  ],
  ts: schemas.map(schema => ({ schema, text: jsonSchemaToTs(schema) })),
}
process.stdout.write(JSON.stringify(out, null, 1))
