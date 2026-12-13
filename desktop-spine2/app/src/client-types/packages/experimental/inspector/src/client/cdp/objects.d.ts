import { type ClientRemoteObjectHandle } from "../../../../../../../client-modules/packages/experimental/inspector/src/shared/bridge/ids.js";
import type { ClientRuntimeRemoteObject } from "../../shared/bridge/messages/runtime/index.js";
export type ClientObjectAllocation = symbol;
export interface ClientRuntimeObjectOptions {
    readonly group?: string;
    readonly generatePreview?: boolean;
    readonly returnByValue?: boolean;
}
export declare class ClientObjectStore {
    private readonly maxObjects;
    private readonly objects;
    private readonly groups;
    private readonly allocations;
    private nextOrdinal;
    constructor(maxObjects: number);
    beginAllocation(): ClientObjectAllocation;
    commitAllocation(allocation: ClientObjectAllocation): void;
    get(handle: ClientRemoteObjectHandle): unknown;
    group(handle: ClientRemoteObjectHandle): string | undefined;
    serialize(value: unknown, options?: ClientRuntimeObjectOptions, allocation?: ClientObjectAllocation): ClientRuntimeRemoteObject;
    release(handle: ClientRemoteObjectHandle): void;
    releaseGroup(group: string): void;
    rollback(allocation: ClientObjectAllocation): void;
    clear(): void;
    private register;
}
