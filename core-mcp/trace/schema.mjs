import { parameterSchemaSpecToJsonSchema } from '../../original-841f76d/packages/core/tools/lib/index.js'
console.log(JSON.stringify(parameterSchemaSpecToJsonSchema({ tools: { type: 'array', required: true, items: { type: 'string' }, description: 'Tool names exactly as that list shows them.' } })))
