import type {} from "../../../locale/src/client/index.js";
import type {} from "../../../../api/session-controller/src/client/index.js";
import type {} from "../../../ui-renderer/src/client/index.js";
import type {} from "../../../ui-session/src/client/index.js";
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import { type MenuKey } from "../../../../../../ported/packages/client/ui-input-trigger/src/client/locales.ts";
export { InputTriggerService } from "../../../../../../client-modules/packages/client/ui-input-trigger/src/client/service.js";
export { InputTriggerController } from "../../../../../../client-modules/packages/client/ui-input-trigger/src/client/controller.js";
export type { InputTriggerControllerDeps, SourceRoster } from "../../../../../../client-modules/packages/client/ui-input-trigger/src/client/controller.js";
export type { MenuViewInjected } from "../../../../../../client-modules/packages/client/ui-input-trigger/src/client/slots.js";
export type { MenuViewProps } from "../../../../../../client-type-fragments/packages/client/ui-input-trigger/src/client/MenuView.js";
export type { MenuKey } from "../../../../../../ported/packages/client/ui-input-trigger/src/client/locales.ts";
export type { ArbitrateKey, ArbitrateOutcome, BeginCommandRequest, CandidateRequest, ClientSessionContext, CommandClaim, ConsumeTokenRequest, HeaderRequest, InsertReferenceRequest, PickOutcome, PickVia, ReferenceCodec, ReferenceInsert, InputTriggerCandidate, InputTriggerCrumb, InputTriggerPick, InputTriggerSource, SubmitAttachment, SubmitEnvelope, SubmitOutcome, TokenSpan, TriggerChar, TriggerGuard, TriggerPosition, } from "../../../../../../client-modules/packages/client/ui-input-trigger/src/types.js";
export type { DetectTrigger, ExactMatch, MenuEvent, MenuReduce, MenuState, TriggerHit } from "../../../../../../client-modules/packages/client/ui-input-trigger/src/core/contract.js";
export type { InputTriggerServiceContract } from "../../../../../../client-modules/packages/client/ui-input-trigger/src/client/contract.js";
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        inputTriggers: import("../../../../../../client-modules/packages/client/ui-input-trigger/src/client/contract.js").InputTriggerServiceContract;
    }
}
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        'slash.menu': MenuKey;
    }
}
export declare const inject: string[];
export declare function apply(ctx: ClientContext): void;
