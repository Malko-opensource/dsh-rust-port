import { sessionDirectory } from "../../../../../api/session-controller/src/client/sessions/directories.js";
import { resolveWorkspacePath } from "../../../../../../../ported/packages/util/workspace-path/src/index.ts";
export function toolFileInject(ctx) {
    return sessionId => ({
        resolveFilePath: path => resolveWorkspacePath(sessionDirectory(ctx.sessions, sessionId), path),
    });
}
