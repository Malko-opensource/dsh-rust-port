import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { WebTerminalId } from "../../../../../../gateway/declarations/packages/api/terminal-controller/src/types.js";
export declare class TerminalBindings {
    private readonly memory;
    get(sessionId: SessionId, contentId: string): WebTerminalId | undefined;
    set(sessionId: SessionId, contentId: string, id: WebTerminalId): void;
    delete(sessionId: SessionId, contentId: string): void;
    clear(): void;
    private key;
}
