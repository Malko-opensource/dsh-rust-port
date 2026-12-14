import type { ToolCallId } from "../../../../../gateway/declarations/packages/llm/llm/src/types.js";
import type { ContentBlock } from "../../../../../gateway/declarations/packages/llm/llm/src/types.js";
import type { JsonValue } from "../../../../../gateway/declarations/packages/util/values/src/index.js";
export interface PtcDispatchStartEventData {
    rootCallId: ToolCallId;
    parentCallId: ToolCallId;
    subCallId: ToolCallId;
    name: string;
    arguments: unknown;
}
export interface PtcDispatchEventData extends PtcDispatchStartEventData {
    isError: boolean;
    content: ContentBlock[];
    meta?: JsonValue;
    error?: {
        name: string;
        code: string;
        reason?: string;
    };
}
declare module "../../../../../gateway/declarations/packages/core/session/src/types.js" {
    interface SessionEventMap {
        'tool/ptc-dispatch-start': PtcDispatchStartEventData;
        'tool/ptc-dispatch': PtcDispatchEventData;
    }
}
declare module "../../../../../gateway/declarations/packages/llm/llm/src/index.js" {
    interface MessageSourceMap {
        'ptc-mode': {
            kind: 'ptc-mode';
        };
    }
}
