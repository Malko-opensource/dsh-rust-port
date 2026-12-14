import { registerHooks, stripTypeScriptTypes } from 'node:module'
import { readFileSync } from 'node:fs'
import { existsSync, realpathSync } from "node:fs"
import { fileURLToPath, pathToFileURL } from 'node:url'
registerHooks({
  resolve(specifier, context, next) {
    try { return next(specifier, context) } catch (error) {
      if (error?.code !== 'ERR_MODULE_NOT_FOUND' || typeof error.url !== 'string') throw error
      const missing = fileURLToPath(error.url)
      const m = /^(.*)\/lib\/(.*)\.js$/.exec(missing)
      if (m) { const src = `${m[1]}/src/${m[2]}.ts`; if (existsSync(src)) return { url: pathToFileURL(realpathSync(src)).href, shortCircuit: true, format: 'module-typescript' } }
      throw error
    }
  },
  load(url, context, next) {
    if (!/\.[cm]?ts$/.test(new URL(url).pathname)) return next(url, context)
    const source = readFileSync(fileURLToPath(url), 'utf8')
    return { format: 'module', source: stripTypeScriptTypes(source, { mode: 'transform', sourceUrl: url }), shortCircuit: true }
  },
})
const m = await import(process.argv[2])
const regs=[]; m.apply({tools:{register:d=>{regs.push(d);return ()=>{}}}})
const d=regs[0]; console.log(Object.keys(d), JSON.stringify(d.parameters), JSON.stringify(d.output.schema)); console.log(await d.execute({text:'x {{item}}'}, {}), d.output.render({}, 'v'))
