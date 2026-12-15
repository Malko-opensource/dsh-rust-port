import type { ChangeRequestCheck, ChangeRequestSnapshot } from "../../../../../../client-types/packages/experimental/forge/src/types.js";
import type { ForgePanelChangeRequest, ForgePanelState } from "../../../../../../gateway/declarations/packages/experimental/client-ui-forge/src/types.js";
import type { ForgePanelKey } from "./locales.js";
export type ChangeRequestTone = 'open' | 'blocked' | 'draft' | 'merged' | 'closed' | 'unknown';
export declare const TONE_LABEL: Record<ChangeRequestTone, ForgePanelKey>;
export type CiSummary = {
    readonly kind: 'none';
} | {
    readonly kind: 'running';
} | {
    readonly kind: 'passed';
} | {
    readonly kind: 'failed';
    readonly count: number;
} | {
    readonly kind: 'cancelled';
    readonly count: number;
};
export interface CheckCounts {
    readonly failed: number;
    readonly running: number;
    readonly passed: number;
    readonly cancelled: number;
    readonly other: number;
}
export type ChangeRequestFlag = 'changesRequested' | 'conflicting' | 'draft';
export type ToneFacts = Pick<ChangeRequestSnapshot, 'state' | 'draft' | 'checksRollup' | 'reviewDecision' | 'mergeability'>;
export declare function toneOf(snapshot: ToneFacts | null): ChangeRequestTone;
export declare function checkCounts(checks: readonly ChangeRequestCheck[]): CheckCounts;
export declare function ciSummary(snapshot: ChangeRequestSnapshot): CiSummary;
export declare function flagOf(snapshot: ChangeRequestSnapshot): ChangeRequestFlag | undefined;
export type ChangeRequestEntry = Pick<ForgePanelChangeRequest, 'url' | 'ref' | 'forge' | 'update' | 'snapshot' | 'reviewRevision'>;
export type ChangesPanelState = Pick<ForgePanelState, 'checkout' | 'repository' | 'local'> & {
    readonly changeRequests: readonly ChangeRequestEntry[];
};
export declare function needsAttention(entry: ForgePanelChangeRequest): boolean;
export declare function defaultExpanded(entries: readonly ForgePanelChangeRequest[]): ReadonlySet<string>;
export declare function openChangeRequestOf(state: ChangesPanelState): ChangeRequestEntry | undefined;
export declare function numberOf(entry: Pick<ForgePanelChangeRequest, 'ref' | 'url'>): number | null;
export declare function checkDuration(check: ChangeRequestCheck): number | undefined;
export declare function mergeBlockers(snapshot: ChangeRequestSnapshot): readonly ForgePanelKey[];
