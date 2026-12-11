import { type InspectorObjectHandle, type InspectorObjectRegistryId } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/cordis/ids.js";
export declare const CORDIS_TREE_SCHEMA_VERSION: 0;
export declare const CORDIS_TREE_MAX_DEPTH = 256;
interface CordisTreeNodeBase {
    readonly objectHandle: InspectorObjectHandle;
}
export interface CordisContextTreeNode extends CordisTreeNodeBase {
    readonly kind: 'context';
    readonly children: readonly CordisTreeNode[];
}
export interface CordisFiberTreeNode extends CordisTreeNodeBase {
    readonly kind: 'fiber';
    readonly uid: number;
    readonly children: readonly [CordisContextTreeNode];
}
export type CordisTreeNode = CordisContextTreeNode | CordisFiberTreeNode;
export interface CordisTreeSnapshot {
    readonly schemaVersion: typeof CORDIS_TREE_SCHEMA_VERSION;
    readonly revision: number;
    readonly objectRegistryId: InspectorObjectRegistryId;
    readonly root: CordisContextTreeNode;
    readonly truncated: boolean;
}
export declare function parseCordisTreeSnapshot(value: unknown, maxNodes: number): CordisTreeSnapshot;
export {};
