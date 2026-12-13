import type { ClientConnectionRpc } from "./wire-types.js";
export type RpcFetch = (input: string | URL, init: RequestInit) => Promise<Response>;
export type RpcStreamOpen = (endpoint: string, payload: unknown, signal: AbortSignal, uplink?: AsyncIterable<unknown>) => AsyncIterable<unknown>;
export declare function createWebConnectionRpc(doFetch?: RpcFetch, openStream?: RpcStreamOpen): ClientConnectionRpc;
