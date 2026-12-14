import type { LocalizedText } from "../../../../../gateway/declarations/packages/util/package-manifest/src/index.js";
export interface SearchKeys {
    readonly fuzzy?: readonly (string | undefined)[];
    readonly substring?: readonly (string | undefined)[];
}
export declare function localizedValues(text: LocalizedText | undefined): readonly string[];
export declare class TextSearchIndex<T> {
    #private;
    constructor(items: readonly T[], keys: (item: T) => SearchKeys);
    update(items: readonly T[], keys: (item: T) => SearchKeys): TextSearchIndex<T>;
    search(query: string): readonly T[];
}
