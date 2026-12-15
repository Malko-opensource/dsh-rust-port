import type { TranslateNS } from "../../../../../ui-slots/src/client/index.js";
import type { AutoReviewDenial } from "./tool-call-model.js";
export interface AutoReviewDenialPresentation {
    summary: string;
    output: string;
}
export declare function normalizeAutoReviewReason(reason: string | null): string | null;
export declare function localizeAutoReviewDenial(denial: AutoReviewDenial, t: TranslateNS<'conversation'>): AutoReviewDenialPresentation;
