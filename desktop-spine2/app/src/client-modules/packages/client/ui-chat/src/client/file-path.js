import { resolveWorkspacePath } from "../../../../../../ported/packages/util/workspace-path/src/index.ts";
import { sessionDirectory } from "../../../../api/session-controller/src/client/sessions/directories.js";
export function sessionFilePath(ctx, sessionId) {
    return path => resolveWorkspacePath(sessionDirectory(ctx.sessions, sessionId), path);
}
