import type { Branded } from "../../../../util/brand/src/index.js";
export type InspectorId<Role extends string> = Branded<Role>;
export declare function inspectorId<Role extends string>(value: string, label: string): InspectorId<Role>;
