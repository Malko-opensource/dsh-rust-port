import type { ChangeRequestActivityItem } from "../../../../../../../client-types/packages/experimental/forge/src/types.js";
export type ActivityCommit = Extract<ChangeRequestActivityItem, {
    readonly kind: 'commit';
}>;
export type ActivityEvent = Exclude<ChangeRequestActivityItem, ActivityCommit>;
export type ActivityEntry = {
    readonly kind: 'commits';
    readonly key: string;
    readonly commits: readonly [ActivityCommit, ...ActivityCommit[]];
} | {
    readonly kind: 'item';
    readonly key: string;
    readonly item: ActivityEvent;
};
export declare function activityEntries(items: readonly ChangeRequestActivityItem[]): readonly ActivityEntry[];
export declare function longBody(body: string): boolean;
