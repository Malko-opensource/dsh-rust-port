import type { SessionId } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { ObservableSnapshot } from "../../../../../../../ported/packages/client/store/src/index.ts";
export interface InspectorChatTarget {
    readonly anchorSeq?: number;
    readonly callId?: string;
    readonly rootCallId?: string;
    readonly nodeKey?: string;
    readonly nodeKind?: string;
    readonly groupKey?: string;
    readonly groupPart?: string;
    readonly turn?: number;
    readonly step?: number;
}
export interface InspectorObjectReference {
    readonly id: string;
    readonly kind: 'node' | 'nodeData' | 'group' | 'groupData' | 'turn' | 'turnData' | 'step' | 'stepData';
    readonly identity: string;
    readonly target: InspectorChatTarget;
    readonly rowKey?: string;
    readonly read: () => unknown;
}
export interface InspectorObjects {
    readonly sessionId: SessionId;
    readonly updates: ObservableSnapshot<object>;
    readonly reference: (value: object) => InspectorObjectReference | undefined;
    readonly row: (key: string) => InspectorObjectReference | undefined;
}
