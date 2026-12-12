// @vitest-environment jsdom
// Replays the original tests/client/load-bundle.spec.ts (bundle loading, source-map localization, package assets)
// against the port's client.js by redirecting the spec's WorkerTunnel import.
import {expect,it,vi} from 'vitest';
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/webworker-runtime/src/client/client.ts',
  async()=>await import('../../../app/src/experimental/webworker-runtime/client.js'));
await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/webworker-runtime/tests/client/load-bundle.spec.ts');

it('the replayed spec ran against the port: its WorkerTunnel import resolves to client.js',async()=>{
  const spec=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/webworker-runtime/src/client/client.ts');
  const port=await import('../../../app/src/experimental/webworker-runtime/client.js');
  expect(spec.WorkerTunnel).toBe(port.WorkerTunnel);
});
