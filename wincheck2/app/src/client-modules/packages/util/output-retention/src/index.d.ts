export type Omitted = {
    kind: 'none';
} | {
    kind: 'exact';
    count: number;
} | {
    kind: 'unknown';
};
export interface PushDecision {
    kept: boolean;
    truncated: boolean;
}
export interface RetainedItems<T> {
    items: T[];
    truncated: boolean;
    seen: number;
    kept: number;
    omitted: Omitted;
}
export interface RetainedText {
    text: string;
    truncated: boolean;
    omittedBytes: Omitted;
}
export type ItemRetentionStrategy = {
    kind: 'head';
    maxItems: number;
};
export type TextRetentionStrategy = {
    kind: 'head';
    maxBytes: number;
} | {
    kind: 'tail';
    maxBytes: number;
} | {
    kind: 'headTail';
    headBytes: number;
    tailBytes: number;
};
export interface RetentionNotice {
    scope: string;
    strategy: 'head' | 'tail' | 'headTail';
    unit: 'items' | 'bytes' | 'chars' | 'lines';
    limit: number | {
        head: number;
        tail: number;
    };
    kept: number;
    omitted: Omitted;
}
export declare class ItemRetainer<T> {
    private readonly maxItems;
    private readonly items;
    private seen;
    private omittedCount;
    constructor(strategy: ItemRetentionStrategy);
    push(item: T): PushDecision;
    finish(): RetainedItems<T>;
}
export declare class TextRetainer {
    private readonly prefixCap;
    private readonly suffixCap;
    private readonly prefixChunks;
    private prefixHeld;
    private readonly suffixChunks;
    private suffixHeld;
    private total;
    constructor(strategy: TextRetentionStrategy);
    push(chunk: Uint8Array | string): PushDecision;
    private omittedAt;
    finish(): RetainedText;
}
export declare function describeOmitted(omitted: Omitted, unit: RetentionNotice['unit']): string;
export declare function formatRetentionNotice(notice: RetentionNotice, recovery: (notice: RetentionNotice) => string): string;
export declare function truncateWithoutSplittingSurrogatePair(text: string, maxChars: number): string;
