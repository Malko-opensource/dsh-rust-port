import type { LocalizedText } from "../../../../../../gateway/declarations/packages/util/package-manifest/src/index.js";
import type { MarketIndexSummary, MarketListingEntry, MarketListingVersion, MarketSort } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { MarketIndexMetadata } from "../../../../../../gateway/declarations/packages/util/plugin-market-index/src/index.js";
export interface DiscoverQuery {
    readonly text: string;
    readonly category: string | null;
    readonly labels: readonly string[];
    readonly sort: MarketSort;
}
export declare const INITIAL_QUERY: DiscoverQuery;
export declare function withText(query: DiscoverQuery, text: string): DiscoverQuery;
export declare function declaredQuery(query: DiscoverQuery, metadata: MarketIndexMetadata): DiscoverQuery;
export interface DisplayDeclaration<T> {
    readonly id: string;
    readonly title: string;
    readonly declaration: T;
}
export declare function displayDeclarations<T extends {
    readonly title: LocalizedText;
}>(declarations: Readonly<Record<string, T>>, resolveText: (text: LocalizedText) => string, language: string): DisplayDeclaration<T>[];
export declare function presentedVersion(entry: MarketListingEntry): MarketListingVersion;
export interface SourceFact {
    readonly kind: 'package' | 'registry' | 'repository' | 'commit' | 'directory';
    readonly value: string;
}
export declare function sourceFacts(name: string, version: MarketListingVersion): SourceFact[];
export declare function indexLabel(index: MarketIndexSummary, resolveText: (text: LocalizedText) => string): string;
export declare function indexMenuItems(indexes: readonly MarketIndexSummary[], resolveText: (text: LocalizedText) => string): {
    readonly id: string;
    readonly label: string;
}[];
