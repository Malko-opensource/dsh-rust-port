import type { InspectorObjectHandle, InspectorObjectRegistryId } from "./ids.js";
export interface InspectorObjectReference {
    readonly registryId: InspectorObjectRegistryId;
    readonly handle: InspectorObjectHandle;
}
export declare function parseInspectorObjectReference(value: unknown): InspectorObjectReference;
