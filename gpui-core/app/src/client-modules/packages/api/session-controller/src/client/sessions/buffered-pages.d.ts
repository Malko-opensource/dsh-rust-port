import type { SessionEventLikeEntry, SessionLiveEventEntry } from "../contract/events.js";
export interface PageRule {
    readonly minMessages: number;
    readonly minTurns: number;
}
export declare function tailPageStart(entries: readonly {
    readonly event: {
        readonly type: string;
    };
}[], rule: PageRule | undefined): number;
export declare function isDurableEntry(entry: SessionEventLikeEntry): entry is SessionLiveEventEntry;
