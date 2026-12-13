import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { SessionId } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
export interface ToolFileInjected {
    resolveFilePath: (path: string) => string;
}
export declare function toolFileInject(ctx: Context): (sessionId: SessionId) => ToolFileInjected;
