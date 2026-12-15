import type { InspectorObjectReference } from "../cordis/object-reference.js";
import type { InspectorJsonValue } from "../../../../../../../client-modules/packages/experimental/inspector/src/shared/json.js";
export type RuntimeRemoteObjectType = 'object' | 'function' | 'undefined' | 'string' | 'number' | 'boolean' | 'symbol' | 'bigint';
export type RuntimeRemoteObjectSubtype = 'array' | 'null' | 'node' | 'regexp' | 'date' | 'map' | 'set' | 'weakmap' | 'weakset' | 'iterator' | 'generator' | 'error' | 'proxy' | 'promise' | 'typedarray' | 'arraybuffer' | 'dataview' | 'webassemblymemory' | 'wasmvalue';
export interface RuntimePropertyPreview {
    readonly name: string;
    readonly type: RuntimeRemoteObjectType | 'accessor';
    readonly value?: string;
    readonly valuePreview?: RuntimeObjectPreview;
    readonly subtype?: RuntimeRemoteObjectSubtype;
}
export interface RuntimeObjectPreview {
    readonly type: RuntimeRemoteObjectType;
    readonly subtype?: RuntimeRemoteObjectSubtype;
    readonly description?: string;
    readonly overflow: boolean;
    readonly properties: readonly RuntimePropertyPreview[];
}
export interface RuntimeRemoteObjectDescriptor {
    readonly type: RuntimeRemoteObjectType;
    readonly subtype?: RuntimeRemoteObjectSubtype;
    readonly className?: string;
    readonly value?: InspectorJsonValue;
    readonly unserializableValue?: string;
    readonly description?: string;
    readonly preview?: RuntimeObjectPreview;
}
export interface RuntimeBackendObjectReference<Handle extends string> {
    readonly handle: Handle;
}
export interface RuntimeRemoteObject<Handle extends string> {
    readonly descriptor: RuntimeRemoteObjectDescriptor;
    readonly object?: RuntimeBackendObjectReference<Handle>;
    readonly semanticReference?: InspectorObjectReference;
}
