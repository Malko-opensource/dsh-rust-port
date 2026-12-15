import type {} from "../../../../../../gateway/declarations/packages/api/remotes/src/types.js";
import type {} from "../../../../../../gateway/declarations/packages/settings/settings/src/types.js";
import { DeveloperToolsPreference } from "../../../../../../client-modules/packages/client/ui-settings/src/client/developer-tools.js";
import { Service } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { SettingsPathOpView } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { SettingsSchemaService } from "./schema.js";
import type { ConfigForm, ConfigFormSnapshot } from "../../../../../../client-modules/packages/client/ui-settings/src/client/config-form-types.js";
import { SettingsDescribeMirror, type SettingsDescribeFace } from "../../../../../../client-modules/packages/client/ui-settings/src/client/settings-mirror.js";
interface ConfigFormSpec<T> {
    namespace: string;
    decode?: (section: unknown) => T | undefined;
}
export declare class ConfigFormController<T> implements ConfigForm<T> {
    private readonly ctx;
    private readonly spec;
    private readonly mirror;
    private readonly schema;
    private readonly store;
    private tail;
    private writeGeneration;
    private disposed;
    private readonly unsubscribe;
    private pendingRevision;
    constructor(ctx: Context, spec: ConfigFormSpec<T>, mirror: SettingsDescribeMirror, schema: SettingsSchemaService);
    getSnapshot(): ConfigFormSnapshot<T>;
    subscribe(listener: () => void): () => void;
    set(field: string, value: unknown): Promise<boolean>;
    unset(field: string): Promise<boolean>;
    mutate(ops: readonly SettingsPathOpView[], expectedRevision?: number): Promise<boolean>;
    private recover;
    dispose(): Promise<void>;
    private enqueue;
    private derive;
    private decode;
}
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        configForms: ConfigForms;
    }
}
export declare class ConfigForms extends Service {
    private readonly forms;
    readonly developerTools: DeveloperToolsPreference;
    private readonly mirror;
    private readonly schema;
    private readonly owner;
    constructor(ctx: Context, config: {
        mirror: SettingsDescribeMirror;
        schema: SettingsSchemaService;
    });
    describe(): SettingsDescribeFace;
    get<T>(entryId: string): ConfigForm<T>;
    whileServed(namespaces: readonly string[], register: (served: ReadonlySet<string>) => () => void): () => void;
}
export {};
