const { ServerEntrySchema } = await import('/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/mcp/mcp-manager/src/entry.ts')
const cases: Array<[unknown, string[]]> = [
  [{ transport: 'stdio', command: 'x' }, []],
  [{ transport: 'sse' }, ['servers', 's']],
  [{ transport: 'stdio', startupTimeoutMs: 0 }, ['servers', 's']],
  [{}, ['servers', 's']],
  [{ transport: 'stdio', toolLoading: 'lazy' }, ['servers', 's']],
  [{ transport: 'stdio', args: [1] }, ['servers', 's']],
  [{ transport: 'stdio', enabled: 'yes' }, ['servers', 's']],
  [{ transport: 'stdio', closeTimeoutMs: 5, toolCallTimeoutMs: 7, reconnect: { enabled: false }, oauth: { clientId: 'c' } }, []],
  [{ transport: 'stdio', enabled: false }, []],
]
const out = cases.map(([input, path]) => { try { return { ok: ServerEntrySchema(input, { path }) } } catch (e) { return { error: String((e as Error).message) } } })
console.log(JSON.stringify(out))
