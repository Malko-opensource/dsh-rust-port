import type { SessionEventLike } from "../../../../../../../../client-types/packages/api/session-controller/src/client/index.js";
import type { InspectorRow } from "../../../../../../../../ported/packages/experimental/session-inspector/src/client/views/table-model.ts";
export declare class SessionLogGroups {
    private turn;
    private step;
    append(row: InspectorRow, event: SessionEventLike): InspectorRow;
    private child;
}
