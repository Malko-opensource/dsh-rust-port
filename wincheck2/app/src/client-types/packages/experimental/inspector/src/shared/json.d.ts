export type InspectorJsonPrimitive = null | boolean | number | string;
export type InspectorJsonValue = InspectorJsonPrimitive | readonly InspectorJsonValue[] | InspectorJsonObject;
export interface InspectorJsonObject {
    readonly [key: string]: InspectorJsonValue;
}
export declare function isJsonValue(value: unknown): value is InspectorJsonValue;
export declare function requireJsonObject(value: unknown, label: string): InspectorJsonObject;
export declare function jsonByteLength(value: InspectorJsonValue): number;
export declare function isPlainObject(value: unknown): value is Record<string, unknown>;
