import { client as C } from './paths.mjs'
const { specTypeSchemas } = await import(C)
for (const sc of [5, 'x', [1], null, {a:1}]) { const r = specTypeSchemas.CallToolResult['~standard'].validate({ content: [], structuredContent: sc }); console.log(JSON.stringify(sc), r.issues ? r.issues.map(i=>i.message).join('; ') : 'ok', JSON.stringify(r.value?.structuredContent)) }
