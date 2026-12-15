import type { ObservableSnapshot } from "../../../../../../../client-types/packages/client/store/src/index.js";
export interface InspectorRow {
    readonly key: string;
    readonly parent?: string;
    readonly depth: number;
    readonly disclosure?: 'open' | 'closed';
}
export interface InspectorDisclosure {
    readonly state: InspectorRow['disclosure'];
    readonly collapsed: boolean;
}
export declare function inspectorRowCollapsed(row: InspectorRow, choices: ReadonlyMap<string, InspectorDisclosure>): boolean;
export declare class InspectorTableHierarchy {
    readonly rows: readonly InspectorRow[];
    private readonly byKey;
    private readonly branches;
    constructor(rows: readonly InspectorRow[], choices: ReadonlyMap<string, InspectorDisclosure>);
    isBranch(key: string): boolean;
    stickyIndexes(index: number): readonly number[];
}
export interface InspectorRecord {
    readonly type: string;
    readonly identity: string;
    readonly location: string;
    readonly time?: number;
    readonly value: unknown;
    readonly summary?: string;
    readonly collapsedSummary?: string;
}
export declare class InspectorRecordSource<T> implements ObservableSnapshot<InspectorRecord | undefined> {
    private readonly source;
    private readonly project;
    private previous;
    private snapshot;
    constructor(source: ObservableSnapshot<T | undefined>, project: (value: T) => InspectorRecord);
    getSnapshot: () => InspectorRecord | undefined;
    subscribe: (listener: () => void) => (() => void);
}
