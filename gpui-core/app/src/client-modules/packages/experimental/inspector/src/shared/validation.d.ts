import { type InspectorId } from "./identity.js";
export declare function exactObject(value: unknown, keys: readonly string[], label: string): Record<string, unknown>;
export declare function exactKeys(value: Record<string, unknown>, keys: readonly string[], label: string): void;
export declare function wireId<Role extends string>(value: unknown, label: string): InspectorId<Role>;
export declare function optionalString<Key extends string>(value: Record<string, unknown>, key: Key): {
    readonly [Property in Key]?: string;
};
export declare function optionalBoolean<Key extends string>(value: Record<string, unknown>, key: Key): {
    readonly [Property in Key]?: boolean;
};
export declare function optionalNonNegativeNumber<Key extends string>(value: Record<string, unknown>, key: Key): {
    readonly [Property in Key]?: number;
};
