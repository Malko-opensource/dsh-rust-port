// Port of packages/client/ui-agent-team/src/client/index.ts @ 841f76d: browser entry registering the task-board
// sections in the subagent catalog. Package '@deepseek-ai/dsh-client-ui-agent-team' (client entry).
import { registerAgentTeamUi } from './mount.js';

export { inject } from './mount.js';

/**
 * Register the task-board locale dictionaries and catalog sections on the Client Context.
 * @param ctx - Client Context with the declared `inject` services available.
 */
export function apply(ctx) {
  registerAgentTeamUi(ctx);
}
