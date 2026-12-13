import { type InspectorSourceBufferOptions } from "../../shared/bridge/buffer.js";
import type { InspectorJsonValue } from "../../shared/json.js";
import type { InspectorStatePublisher } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/bridge/publisher.js";
import type { InspectorSourceDescriptor } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/bridge/messages/observation.js";
export declare class ClientBridgePublisher implements InspectorStatePublisher {
    private readonly maxBufferedBytes;
    private readonly records;
    private active;
    private flushTimer;
    private closed;
    constructor(options: InspectorSourceBufferOptions, maxBufferedBytes: number);
    publish(topic: string, payload: InspectorJsonValue, monotonicMs?: number): void;
    setState(topic: string, payload: InspectorJsonValue, monotonicMs?: number): void;
    connect(socket: WebSocket, source: InspectorSourceDescriptor): void;
    accept(socket: WebSocket): void;
    replace(socket: WebSocket): void;
    disconnect(socket: WebSocket): void;
    close(): void;
    private flush;
    private scheduleFlush;
}
