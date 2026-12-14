// Port check of remote-connection, desktop profile: the original apply spec runs with the plugin entry replaced by the
// port (register.js, which mounts the product's generated Remote); only its Desktop case applies. The browser-profile
// cases (settings section, link login, pairing, QR, clipboard toasts) are deferred with that UI and skipped by name in
// the port run, so a case the spec adds runs, and fails, until it is classified.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-remote-connection.test.js
// Baseline (the original entry, every case): REMOTE_CONNECTION_ORIGINAL=1 npx vitest run ... (same file)
import {beforeEach,expect,test,vi} from 'vitest';
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/remote-connection/src/client/index.ts',async importOriginal=>
  process.env.REMOTE_CONNECTION_ORIGINAL==='1' ? importOriginal() : import('../../../app/src/experimental/remote-connection/register.js'));
const baseline=process.env.REMOTE_CONNECTION_ORIGINAL==='1';
const BROWSER_PROFILE=new Set([
  'keeps one navigation entry and replaces QR, link login, and pairing approvals together',
  'registers localized content and removes the section and generated namespace when unloaded',
  'keeps the clipboard unchanged when a registered copy action runs before the deployment is read',
  'aborts an outstanding status RPC and drains plugin teardown without its network response',
  'aborts an outstanding loginUrl RPC and drains plugin teardown without its network response',
  'appends ordered options without replacing the cards and keeps other entries and login state when one unloads',
  'shares an existing invitation with replacement content and restores its remaining lifetime on unload',
  'activates early replacement registrations with the owner and delegates creation and cancellation',
  'keeps copy feedback in the shell after the settings panel closes and localizes failures',
  'keeps a late clipboard outcome in the shell without warning a reopened settings panel',
  'shows and copies a loopback login link, then drops it when the Host stops permitting it',
  'requests a new link when the advertised address changes between eligible addresses',
  'copies the clean address after a credential read fails and reports clipboard outcomes in en',
  'copies the clean address after a credential read fails and reports clipboard outcomes in zh',
  'keeps plugin disposal pending until a clipboard write settles',
  'submits approval through the shared namespace and keeps its notice outside Settings',
  'shares owner approval with appended options across panel replacement',
  'preserves QR navigation while refusing pairing controls and reads without owner access',
  'aborts a pending pairing read and decision when the shared plugin unloads',
]);
beforeEach(context=>{ if(!baseline && BROWSER_PROFILE.has(context.task.name)) context.skip(); });
test('the spec reaches the port',async()=>{
  const entry=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/remote-connection/src/client/index.ts');
  expect(entry.apply===(await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/client/remote-connection/src/client/index.ts')).apply).toBe(baseline);
  expect(entry.inject).toEqual(['slots','locale','remote','remoteAccess','resources']);
});
await import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/client/remote-connection/tests/apply.client.spec.ts')['../../../../dsh-rust-port-checks/original-841f76d/packages/client/remote-connection/tests/apply.client.spec.ts']();
