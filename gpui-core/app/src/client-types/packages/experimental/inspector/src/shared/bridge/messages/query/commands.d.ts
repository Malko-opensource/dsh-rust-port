import type { CordisRuntimeTree } from "../../../../../../../../../client-modules/packages/experimental/inspector/src/shared/cordis/model.js";
export interface CordisTreeGetQuery {
    readonly op: 'cordis-tree/get';
}
export type InspectorQuery = CordisTreeGetQuery;
export interface CordisTreeGetResult {
    readonly op: 'cordis-tree/get';
    readonly tree: CordisRuntimeTree;
}
export type InspectorQueryResult = CordisTreeGetResult;
export type InspectorQueryResultFor<Query extends InspectorQuery> = Extract<InspectorQueryResult, {
    op: Query['op'];
}>;
export interface InspectorQueryError {
    readonly code: 'invalid-request' | 'stale-source' | 'result-too-large' | 'internal-error';
    readonly message: string;
}
export interface InspectorQueryRequester {
    request<Query extends InspectorQuery>(query: Query): Promise<InspectorQueryResultFor<Query>>;
}
