import net from 'node:net'
const server = net.createServer(() => {}).listen(0)
await new Promise(r => server.on('listening', r))
const url = `http://127.0.0.1:${server.address().port}/`
const describe = (error) => { const cause = error instanceof Error && error.cause !== undefined ? error.cause : error; if (cause instanceof Error) { const code = cause.code; return typeof code === 'string' ? `${code}: ${cause.message}` : cause.message } return String(cause) }
try { await fetch(url, { signal: AbortSignal.timeout(200) }) } catch (e) { console.log('timeout:', JSON.stringify(describe(e)), e.name) }
const c = new AbortController(); setTimeout(() => c.abort(), 200)
try { await fetch(url, { signal: c.signal }) } catch (e) { console.log('abort:', JSON.stringify(describe(e)), e.name) }
try { await fetch('http://127.0.0.1:9/', {}) } catch (e) { console.log('refused:', JSON.stringify(describe(e))) }
try { await fetch('http://nonexistent.invalid/', {}) } catch (e) { console.log('dns:', JSON.stringify(describe(e))) }
try { await fetch('not a url', {}) } catch (e) { console.log('badurl:', JSON.stringify(describe(e))) }
for (const t of ['not json', '', 'null']) { try { const v = await new Response(t).json(); console.log('json ok', v) } catch (e) { console.log('json:', JSON.stringify(describe(e))) } }
server.close(); process.exit(0)
