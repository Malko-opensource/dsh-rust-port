import type { InspectorRow } from "./table-model.js";
export interface InspectorTypeMatches {
    readonly rows: readonly InspectorRow[];
    readonly matches: ReadonlySet<string>;
}
export declare class InspectorTypeFilter {
    readonly query: string;
    private readonly needle;
    constructor(query: string);
    get active(): boolean;
    matches(type: string | undefined): boolean;
    apply(rows: readonly InspectorRow[], typeOf: (key: string) => string | undefined): InspectorTypeMatches;
    suggest(rows: readonly InspectorRow[], typeOf: (key: string) => string | undefined): Promise<readonly string[]>;
}
