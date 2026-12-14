import type {} from "../../../../../../client-types/packages/client/ui-session/src/client/index.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ISessions } from "../../../../api/session-controller/src/client/contract/sessions.js";
import type { SessionReadModel } from "./model.js";
export declare function installReadingAcknowledgements(ctx: Context, sessions: Pick<ISessions, 'list' | 'binding'>, reading: Pick<SessionReadModel, 'state' | 'acknowledge'>): void;
