// @vitest-environment jsdom
// Port check of client-ui-office-frame-forwarding/src/client/connection.ts, a module without UI: the original package's
// own spec (tests/connection.client.spec.ts) runs unchanged with the original connection module, and the frame-forwarding
// module it builds sessions from, replaced by the ported modules. Each original assertion then holds for the port.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-office-connection.test.js
import {expect,test,vi} from 'vitest';

vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/connection.ts',
  ()=>import('../../../app/src/experimental/client-ui-office-frame-forwarding/connection.js'));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/frame-forwarding.ts',
  ()=>import('../../../app/src/client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/frame-forwarding.js'));

test('the original spec reaches the ported connection',async()=>{
  const used=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/connection.ts');
  const ported=await import('../../../app/src/experimental/client-ui-office-frame-forwarding/connection.js');
  expect(used.OfficeConnection).toBe(ported.OfficeConnection);
});

await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/tests/connection.client.spec.ts');
