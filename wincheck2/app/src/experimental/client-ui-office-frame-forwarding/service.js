// Port of client-ui-office-frame-forwarding/src/client/service.ts: one Remote connection and retained bodies shared by
// every Office tab. The connection, engine events, and retained bodies outlive individual preview bodies.
import { randomUUID } from '../../ported/packages/util/crypto/src/browser-base64.js';
import { RetainedOfficeViews } from '../../client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/retained-views.js';
import { OfficeConnection } from './connection.js';

export class OfficePreviewClient {
  /** Remote operations and shared views used by every preview body. */
  connection;
  /** Tab-owned bodies preserve native sessions and bounded drawing caches while hidden. */
  views;

  /**
   * Subscribe to engine events for this renderer until the plugin scope is disposed.
   * @param ctx - Client plugin scope with the mounted `officePreview` Remote namespace.
   * @param frames - Renderer-side frame forwarding.
   */
  constructor(ctx, frames) {
    const remote = ctx.remote.officePreview;
    const clientId = randomUUID();
    const connection = new OfficeConnection(frames, remote, (documentId, carrierFailed) => ctx.remote.$stream({
      name: 'Office document lease', carrierFailed, open: signal => remote.retain(documentId, clientId, signal),
      ended: () => new Error('Office document lease ended.'),
    }));
    this.connection = connection;
    this.views = new RetainedOfficeViews((error) => { ctx.logger.warn(error); });
    const events = ctx.remote.$stream({
      name: 'Office preview events', open: signal => remote.events(signal),
      ended: () => new Error('Office preview events ended.'),
    });
    // The Gateway retries carrier failures itself; a thrown error ends the stream for good, so no later engine failure
    // could reach the views. Disposal ends the loop without an error.
    void (async () => {
      for await (const frame of events) {
        frame.accept();
        connection.dispatch(frame.value);
      }
    })().catch((error) => {
      ctx.logger.warn(error);
      const message = error instanceof Error ? error.message : String(error);
      connection.failAll(new Error(`Office engine events are unavailable: ${message}`, { cause: error }));
    });
    ctx.effect(() => async () => {
      this.views.dispose();
      try { await connection.dispose(); } finally { await events.dispose(); }
    });
  }
}
