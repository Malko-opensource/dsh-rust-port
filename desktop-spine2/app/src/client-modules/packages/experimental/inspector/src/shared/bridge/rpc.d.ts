import { type InspectorSourceGeneration, type InspectorSourceId } from "./ids.js";
import type { InspectorQuery, InspectorQueryError, InspectorQueryRequester, InspectorQueryResultFor } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/bridge/messages/query/commands.js";
import type { InspectorQueryRequestFrame } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/bridge/messages/query/frames.js";
export interface InspectorQuerySender {
    send(frame: InspectorQueryRequestFrame): void;
}
export interface InspectorQueryConnectionOptions {
    readonly timeoutMs: number;
    readonly maxFrameBytes: number;
}
export declare class InspectorQueryRemoteError extends Error {
    readonly code: InspectorQueryError['code'];
    constructor(code: InspectorQueryError['code'], message: string);
}
export declare class InspectorQueryConnection implements InspectorQueryRequester {
    private readonly options;
    private readonly pending;
    private active;
    private nextRequestId;
    private closed;
    constructor(options: InspectorQueryConnectionOptions);
    connect(sourceId: InspectorSourceId, generation: InspectorSourceGeneration, sender: InspectorQuerySender): void;
    request<Query extends InspectorQuery>(query: Query): Promise<InspectorQueryResultFor<Query>>;
    receive(value: unknown): boolean;
    disconnect(reason: string): void;
    close(reason?: string): void;
    private rejectPending;
}
