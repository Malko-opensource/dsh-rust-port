// @vitest-environment node
// Replays the original tests/transport/tunnel-client.spec.ts (frame-level WorkerTunnel behavior: unary, streamed,
// refused, aborted, logical streams, worker failure, refusal warnings verbatim) against the port's client.js by
// redirecting the spec's WorkerTunnel import. The spec registers its own cases at import time.
import {expect,it,vi} from 'vitest';
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/webworker-runtime/src/client/client.ts',
  async()=>await import('../../../app/src/experimental/webworker-runtime/client.js'));
await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/webworker-runtime/tests/transport/tunnel-client.spec.ts');

it('the replayed spec ran against the port: its WorkerTunnel import resolves to client.js',async()=>{
  const spec=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/webworker-runtime/src/client/client.ts');
  const port=await import('../../../app/src/experimental/webworker-runtime/client.js');
  expect(spec.WorkerTunnel).toBe(port.WorkerTunnel);
});
