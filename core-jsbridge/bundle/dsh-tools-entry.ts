// `@deepseek-ai/dsh-tools` for local JavaScript plugins that cannot resolve an installed build:
// the original's public tool-definition helpers (src/schema.ts) plus, under `__dsh` names, the
// two pieces the host uses to normalize a JavaScript tool's success value as the original
// pipeline does (output-schema validation and ToolOutputError).
export * from '../../original-841f76d/packages/core/tools/src/schema.ts'
export { validateJsonSchemaValue as __dshValidateJsonSchemaValue } from '../../original-841f76d/packages/core/tools/src/json-schema.ts'
export { ToolOutputError as __dshToolOutputError } from '../../original-841f76d/packages/core/tools/src/contracts.ts'
