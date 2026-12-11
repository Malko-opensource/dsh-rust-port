import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { PlanDocument } from "./plan.js";
declare module "../../../../../../client-types/packages/client/ui-sidebar-right/src/client/index.js" {
    interface SidebarRightResourceParamsMap {
        'plan-review': {
            planReview: PlanDocument;
        };
    }
}
export declare function reviewPreviewAddress(sessionId: SessionId, requestKey: string): string;
export declare function isReviewPreviewAddress(address: string): boolean;
