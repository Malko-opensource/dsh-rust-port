import { BrowserMcpConfig, validateBrowserMcpConfig } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/experimental/browser-use-runtime/src/mcp.ts'
const cases: unknown[] = [
  { mode: 'launch' }, { mode: 'launch', headless: false, executablePath: '/x', toolCallTimeoutMs: 5, extra: 1 },
  { mode: 'launch', executablePath: '  ' }, { mode: 'launch', toolCallTimeoutMs: 0 }, { mode: 'launch', toolCallTimeoutMs: 0.5 },
  { mode: 'attach', endpoint: 'http://127.0.0.1:9222' }, { mode: 'attach', endpoint: 'ws://h/devtools/browser/x' },
  { mode: 'attach', endpoint: 'http://localhost:bad/path' }, { mode: 'attach', endpoint: 'ftp://h' }, { mode: 'attach' },
  { mode: 'attach', endpoint: 'http://h x' }, { mode: 'attach', endpoint: 'HTTP://h' }, { mode: 'other' }, {}, null, undefined,
  { mode: 'attach', endpoint: 'https://h', headless: true }, { mode: 'launch', headless: 'yes' }, { mode: 'launch', toolCallTimeoutMs: '5' },
]
for (const c of cases) {
  let out: string
  try { const v = BrowserMcpConfig(c as any); try { validateBrowserMcpConfig(v); out = 'OK ' + JSON.stringify(v) } catch (e: any) { out = 'VALIDATE ' + e.message } }
  catch (e: any) { out = 'SCHEMA ' + e.message }
  console.log(JSON.stringify([c ?? null, out]))
}
