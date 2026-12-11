// Port of packages/experimental/client-ui-sidechat/src/client/control.ts: side creation and its outcome notice.
import { createSnapshotStore } from '../../ported/packages/client/store/src/index.ts';
import { sidechatAddress } from '../../client-modules/packages/experimental/client-ui-sidechat/src/client/resource.js';

/** Client plugin bundles do not share error-class identity, so the Host refusal is told by name and code. */
function forkUnavailable(error) {
  return error instanceof Error && error.name === 'SessionForkError'
    && error.rpcError?.code === 'session/fork-unavailable';
}

/** Forks at the latest completed Turn and opens the child beside the Session that was on screen. */
export class SidechatControl {
  notice = createSnapshotStore(null);
  serial = 0;
  closed = false;
  constructor(ctx) { this.ctx = ctx; }

  fork(sessionId) {
    const main = this.ctx.sidebarRight.mounted.getSnapshot();
    if (main === undefined) {
      this.ctx.logger.warn('Side conversation not created: no conversation is on screen');
      return;
    }
    if (this.ctx.sessions.list.getSnapshot().byId[sessionId]?.origin === 'subagent') {
      this.notice.set({ serial: ++this.serial, key: 'subagentSource' });
      return;
    }
    void this.create(sessionId, main);
  }

  dispose() { this.closed = true; }

  dismiss() { this.notice.set(null); }

  async create(sessionId, main) {
    let childId;
    try {
      await this.ctx.sessions.fork({ sessionId, origin: 'side', increaseTitle: true, onCreated: (id) => { childId = id; } });
    } catch (error) {
      if (childId === undefined && !this.closed) {
        this.notice.set({ serial: ++this.serial, key: forkUnavailable(error) ? 'noTurn' : 'createFailed' });
      }
      if (forkUnavailable(error)) return;
      this.ctx.logger.error(childId === undefined ? 'Side conversation creation failed' : 'Side conversation setup failed after creation', error);
    }
    if (childId !== undefined && !this.closed) this.ctx.sidebarRight.openResourceIn(main, sidechatAddress(childId));
  }
}
