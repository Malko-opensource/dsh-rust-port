import { type ClientRemote } from "../../../../../../gateway/declarations/packages/api/gateway/src/client/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { TerminalRemote } from "../../../../../../client-types/packages/api/terminal-controller/src/client/model.js";
import type { WebTerminalInfo } from "../../../../../../gateway/declarations/packages/api/terminal-controller/src/types.js";
export type TerminalRosterListener = (terminals: readonly WebTerminalInfo[]) => void;
export declare class TerminalRosters {
    private readonly gateway;
    private readonly remote;
    private readonly received;
    private readonly failed;
    private readonly entries;
    private readonly stopping;
    constructor(gateway: Pick<ClientRemote, '$stream'>, remote: Pick<TerminalRemote, 'watch'>, received: (sessionId: SessionId, terminals: readonly WebTerminalInfo[]) => void, failed: (error: unknown) => void);
    watch(sessionId: SessionId, listener: TerminalRosterListener): () => void;
    resume(): void;
    dispose(): Promise<void>;
    private open;
    private notify;
    private stop;
    private track;
}
