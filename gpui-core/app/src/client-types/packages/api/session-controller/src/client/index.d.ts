import type {} from "../../../../../../gateway/declarations/packages/core/agent/src/types.js";
import type {} from "../../../../client/file-upload/src/client/index.js";
import type {} from "../remote-events.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
export { createSessionControlStream, SessionEventStream, SESSION_SEARCH_RESULT_LIMIT, SESSION_SEARCH_SNIPPET_MAX_CODE_POINTS, } from "./transport.js";
export type { ClientSessionPageRequest, SessionControlStream, SessionControlStreamOptions, SessionEventStreamOptions, SessionJournalChange, SessionRemote, } from "./transport.js";
export { createScope, scopeOf } from "../../../../../../client-modules/packages/api/session-controller/src/client/scope.js";
export type { AgentContext, AgentScopeHandle } from "../../../../../../client-modules/packages/api/session-controller/src/client/scope.js";
export { SessionCreateError, SessionForkError } from "./sessions/service.js";
export type { SessionBinding, SessionListState, SessionSummary } from "./sessions/service.js";
export type { SessionListPhase, SessionListSnapshot, SessionSearchResultItem, SessionProjectionSnapshot, } from "./sessions/manager.js";
export type { Session } from "./sessions/session.js";
export type { ProjectionsBaseline, ProjectionValueStore, SessionProjectionMap, UseProjection, } from "./sessions/projection-store.js";
export type { BeginSubmissionInput, ISession, PendingSubmissionRetirement, ProjectionsFace, SessionFace, SubmissionHandle, } from "../../../../../../client-modules/packages/api/session-controller/src/client/contract/session.js";
export type { ISessions, SessionReference, SessionRetainInfo, SessionRetainOptions, SessionTarget, } from "../../../../../../client-modules/packages/api/session-controller/src/client/contract/sessions.js";
export { MutableSessionEventSource } from "../../../../../../client-modules/packages/api/session-controller/src/client/contract/events.js";
export type { AssistantLiveChunkEvent, SessionAssistantSettlementEntry, SessionEventChange, SessionEventLike, SessionEventLikeEntry, SessionEventSource, SessionEventWindow, SessionLiveEventEntry, SessionTransientEventEntry, } from "../../../../../../client-modules/packages/api/session-controller/src/client/contract/events.js";
export type { OpenState, PendingSubmission, PendingSubmissionAttachment, PendingSubmissionFileAttachment, PendingSubmissionImage, PendingSubmissionImageAttachment, PendingSubmissionPlacement, PromptError, SessionSnapshot, } from "../../../../../../client-modules/packages/api/session-controller/src/client/contract/snapshot.js";
export interface SessionReferenceSourceMap {
    controllerOperation: unknown;
    gateway: unknown;
}
export type SessionReferenceSource = Extract<keyof SessionReferenceSourceMap, string>;
export interface SessionRetainFacetMap {
}
export type SessionRetainFacet = Extract<keyof SessionRetainFacetMap, string>;
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        sessions: import("../../../../../../client-modules/packages/api/session-controller/src/client/contract/sessions.js").ISessions;
    }
}
export declare const inject: string[];
export declare function apply(ctx: Context): void;
