import type { InspectorId, InspectorSourceGeneration, InspectorSourceId } from "../../../../../../../../../client-modules/packages/experimental/inspector/src/shared/bridge/ids.js";
import { INSPECTOR_PROTOCOL_VERSION } from "../../../../../../../../../client-modules/packages/experimental/inspector/src/shared/bridge/version.js";
import type { InspectorQuery, InspectorQueryError, InspectorQueryResult } from "./commands.js";
export type InspectorQueryRequestId = InspectorId<'InspectorQueryRequestId'>;
export interface InspectorQueryRequestFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'query/request';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly requestId: InspectorQueryRequestId;
    readonly query: InspectorQuery;
}
export interface InspectorQueryResponseFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'query/response';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly requestId: InspectorQueryRequestId;
    readonly outcome: {
        readonly ok: true;
        readonly result: InspectorQueryResult;
    } | {
        readonly ok: false;
        readonly error: InspectorQueryError;
    };
}
