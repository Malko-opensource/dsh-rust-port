import type { ClientRemote } from "../../../../../../../gateway/declarations/packages/api/gateway/src/client/index.js";
import type { CommandSubmitAttachment } from "../../../../../../../gateway/declarations/packages/interaction/commands/src/types.js";
import type { SessionId } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { SubagentInterruptReceipt, SubagentPromptReceipt, SubagentPromptRequest } from "../../../../../../../gateway/declarations/packages/subagent/subagent/src/client.js";
import type { RemoteResult } from "../../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { SessionRemote } from "../../../../../../../client-types/packages/api/session-controller/src/client/transport.js";
export interface SessionCommandsRemote {
    execute(agentId: SessionId, line: string, attachments: readonly CommandSubmitAttachment[], signal?: AbortSignal): Promise<RemoteResult<object | undefined>>;
}
export interface SessionSubagentsRemote {
    prompt(request: SubagentPromptRequest, signal?: AbortSignal): Promise<RemoteResult<SubagentPromptReceipt>>;
    interruptByUser(childSessionId: SessionId): Promise<RemoteResult<SubagentInterruptReceipt>>;
}
export interface SessionRemotes {
    readonly $stream: ClientRemote['$stream'];
    readonly commands: SessionCommandsRemote;
    readonly session: SessionRemote;
    readonly subagents: SessionSubagentsRemote;
}
