import type { ClientRemote } from "../../../../../../gateway/declarations/packages/api/gateway/src/client/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { JsonValue } from "../../../../../../gateway/declarations/packages/util/values/src/index.js";
export type WatchToolResult = (seq: number, publish: (value: JsonValue | undefined) => void) => () => void;
export declare function createToolResultWatcher(remote: Pick<ClientRemote, '$stream' | 'toolResults'>, sessionId: SessionId, report: (error: unknown) => void): WatchToolResult;
