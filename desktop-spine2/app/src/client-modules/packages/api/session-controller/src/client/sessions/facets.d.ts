import type { SessionRetainInfo, SessionRetainOptions } from "../contract/sessions.js";
import type { SessionReferenceSource, SessionRetainFacet } from "../../../../../../../client-types/packages/api/session-controller/src/client/index.js";
export declare function heldFacets(facets: SessionRetainOptions['facets']): readonly SessionRetainFacet[];
export interface RetainedUse {
    readonly source: SessionReferenceSource;
    readonly facets: readonly SessionRetainFacet[];
    readonly connected: boolean;
}
export declare const EMPTY_RETAIN_INFO: SessionRetainInfo;
export declare function shiftRetention(info: SessionRetainInfo, use: RetainedUse, delta: 1 | -1): SessionRetainInfo;
