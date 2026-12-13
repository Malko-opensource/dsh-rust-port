import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { WebTerminalId } from "../../../../../../gateway/declarations/packages/api/terminal-controller/src/types.js";
export interface TerminalCloseRequest {
    readonly sessionId: SessionId;
    readonly id: WebTerminalId;
    readonly title: string;
}
export declare class TerminalCloseRequests {
    private readonly requests;
    constructor();
    pending(): readonly TerminalCloseRequest[];
    save(request: TerminalCloseRequest): void;
    remove(id: WebTerminalId): void;
    private load;
}
