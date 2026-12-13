import type { ToolCallId } from "../../../../../gateway/declarations/packages/llm/llm/src/types.js";
export interface PresentedFile {
    path: string;
    description?: string;
}
declare module "../../../../../gateway/declarations/packages/core/session/src/types.js" {
    interface SessionEventMap {
        'deliverables/presented': {
            turn: number;
            callId: ToolCallId;
            files: PresentedFile[];
        };
    }
}
