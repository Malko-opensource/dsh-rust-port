/** Host entry for the shared Typert runtime registry. */
import type { z } from 'zod';
import type { TypertDisposer } from "../../protocol/src/index.js";
import type { TypertContribution, TypertFace, TypertPackageFilter, TypertPackageRecord, TypertSchemaFilter, TypertSchemaRecord } from "./types.js";
export { default, TypertRegistry, typertEndpoint, typertKey, typertPackageKey } from "./service.js";
export type * from "./types.js";
declare module "../../protocol/src/index.js" {
    interface TypertRegistryContract {
        register(contribution: TypertContribution): TypertDisposer;
        get(key: string): TypertSchemaRecord | undefined;
        resolve(key: string): TypertSchemaRecord;
        list(filter?: TypertSchemaFilter): TypertSchemaRecord[];
        getPackage(packageName: string, face?: TypertFace): TypertPackageRecord | undefined;
        listPackages(filter?: TypertPackageFilter): TypertPackageRecord[];
        toJSONSchema(key: string, params?: z.core.ToJSONSchemaParams): z.core.JSONSchema.BaseSchema;
    }
}
