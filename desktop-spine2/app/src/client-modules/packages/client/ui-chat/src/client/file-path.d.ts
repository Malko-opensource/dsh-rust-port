import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
export declare function sessionFilePath(ctx: Context, sessionId: SessionId): (path: string) => string;
