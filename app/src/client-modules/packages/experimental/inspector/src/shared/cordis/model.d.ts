import { type InspectorId } from "../identity.js";
export declare const CORDIS_RUNTIME_TREE_SCHEMA_VERSION: 0;
export type CordisRuntimeSourceId = InspectorId<'CordisRuntimeSourceId'>;
export type CordisRuntimeSourceKind = 'host' | 'client';
export type CordisRuntimeConnection = {
    readonly state: 'connected';
} | {
    readonly state: 'disconnected';
    readonly reason: string;
};
export interface CordisRuntimeSource {
    readonly sourceId: CordisRuntimeSourceId;
    readonly kind: CordisRuntimeSourceKind;
    readonly label: string;
}
export interface CordisRuntimeContext {
    readonly kind: 'context';
    readonly children: readonly CordisRuntimeNode[];
}
export interface CordisRuntimeFiber {
    readonly kind: 'fiber';
    readonly uid: number;
    readonly children: readonly [CordisRuntimeContext];
}
export type CordisRuntimeNode = CordisRuntimeContext | CordisRuntimeFiber;
export interface CordisRuntimeRealm {
    readonly source: CordisRuntimeSource;
    readonly connection: CordisRuntimeConnection;
    readonly revision: number;
    readonly truncated: boolean;
    readonly root: CordisRuntimeContext;
}
export interface CordisRuntimeTree {
    readonly schemaVersion: typeof CORDIS_RUNTIME_TREE_SCHEMA_VERSION;
    readonly host: CordisRuntimeRealm | null;
    readonly clients: readonly CordisRuntimeRealm[];
}
export declare function parseCordisRuntimeTree(value: unknown): CordisRuntimeTree;
export declare function cordisRuntimeSourceId(value: string): CordisRuntimeSourceId;
