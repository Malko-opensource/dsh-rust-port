import { createCuaApi } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/experimental/cua/src/api.ts'
const sent: unknown[] = []
const api = createCuaApi(async (request: any) => {
  if (request.method === 'getCapabilities') return { platform: 'darwin', permissions: { accessibility: true, screenRecording: true }, sessionLocked: null, systemInput: false, methods: [], appLevelAccessibility: true, keyboard: [], browser: false, coordinateSpace: 'screenshot-pixels' }
  if (request.method === 'getApp') return { appHandle: 'a', name: 'n', running: true }
  sent.push(request)
  return { dispatched: true, hoverRoute: 'system-pointer', systemPointerMoved: true }
})
const app = await api.getApp('n' as any)
const win = await app.getWindow('w')
for (const options of [{ relative: true }, { relative: null }, { relative: 'yes' }, { extra: 1, relative: false }]) {
  try { await win.mouseMove([1, 2], options as any); console.log(JSON.stringify(sent.at(-1))) }
  catch (e: any) { console.log('ERR', e.message) }
}
