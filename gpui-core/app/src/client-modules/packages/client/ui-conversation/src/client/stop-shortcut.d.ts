import type { ISessions } from "../../../../api/session-controller/src/client/contract/sessions.js";
import type { SessionBinding } from "../../../../../../client-types/packages/api/session-controller/src/client/sessions/service.js";
import type { Shortcuts } from "../../../../../../client-types/packages/client/shortcuts/src/client/index.js";
import type { UiSession } from "../../../../../../client-types/packages/client/ui-session/src/client/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
export declare function installStopShortcut(shortcuts: Shortcuts, sessions: ISessions, openTurn: (binding: SessionBinding) => ObservableSnapshot<number | undefined>, uiSession: UiSession, cancel: (sessionId: SessionId) => void): () => void;
