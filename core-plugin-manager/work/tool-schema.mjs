const tools = await import(process.argv[2] + '/lib/types/tools.js')
let def
tools.apply({ tools: { register: (d) => { def = d } }, pluginManager: {}, sandboxPolicy: {} })
console.log(JSON.stringify({ name: def.name, description: def.description, parameters: def.parameters, output: def.output.schema, keys: Object.keys(def) }))
