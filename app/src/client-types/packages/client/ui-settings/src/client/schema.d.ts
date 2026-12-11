import { Service } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import Schema from "../../../../../../gateway/declarations/vendor/schemastery/src/index.js";
export type SchemaNode = Schema;
export declare class SettingsSchemaService extends Service {
    constructor(ctx: Context);
    rehydrate(serialized: unknown): SchemaNode;
    validate(schema: SchemaNode, draft: unknown): string | undefined;
    nodeAtPath(root: SchemaNode, path: readonly string[]): SchemaNode | undefined;
    getPath(value: unknown, path: readonly string[]): unknown;
    hasPath(value: unknown, path: readonly string[]): boolean;
    setPath(root: Record<string, unknown>, path: readonly string[], value: unknown): Record<string, unknown>;
    deletePath(root: Record<string, unknown>, path: readonly string[]): Record<string, unknown>;
}
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        settingsSchema: SettingsSchemaService;
    }
}
