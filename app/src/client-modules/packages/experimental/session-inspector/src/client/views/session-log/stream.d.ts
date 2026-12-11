import type { StreamChunk } from "../../../../../../../../gateway/declarations/packages/llm/llm/src/index.js";
import type { InspectorRow } from "../../../../../../../../ported/packages/experimental/session-inspector/src/client/views/table-model.ts";
export declare class AssistantLogStream {
    private readonly parent;
    private readonly blocks;
    private count;
    constructor(parent: string);
    get length(): number;
    append(chunk: StreamChunk): {
        readonly key: string;
        readonly index: number;
        readonly position: number;
        readonly row: InspectorRow;
        readonly header?: {
            readonly position: number;
            readonly row: InspectorRow;
        };
        readonly collapsed?: {
            readonly key: string;
            readonly summary: string;
        };
    };
}
