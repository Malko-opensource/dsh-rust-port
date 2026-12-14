import {createToolResultWatcher} from "../client-modules/packages/client/ui-trajectory/src/client/watch-tool-result.js";
export function createSessionResultWatcher(ctx, sessionId) {
  return createToolResultWatcher(ctx.remote, sessionId, (error) => {
                    ctx.logger.warn('live tool result unavailable: %s', error);
                });
}
