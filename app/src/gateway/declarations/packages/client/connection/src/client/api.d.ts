/** Browser-safe Connection protocol and shared application value exports. */
export type { ClientRequest, RpcMessage, RpcRequest, RpcResponse, RpcResult, ServerResponse, } from "../rpc.js";
export { RpcId, transportError } from "../rpc.js";
export type { SessionId, SessionEvent } from "../../../../core/session/src/types.js";
export type { MessageId } from "../../../../llm/llm/src/types.js";
export type { ContentBlock, StreamChunk } from "../../../../llm/llm/src/types.js";
import type { RpcResponse, RpcResult } from "../rpc.js";
/**
 * Return the business result carried by an RPC response.
 * @param response - RPC response to unwrap.
 * @returns the response's business result.
 */
export declare function resultOf<T>(response: RpcResponse<T>): RpcResult<T>;
