import { Service } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { ScriptRealm, ScriptRealmCreateOptions, ScriptRealmFactory, ScriptRealmId } from "../../../../../../client-modules/packages/client/script-realm/src/client/types.js";
export type { ScriptRealm, ScriptRealmCreateOptions, ScriptRealmFactory, ScriptRealmId, ScriptRealmScript } from "../../../../../../client-modules/packages/client/script-realm/src/client/types.js";
export declare class ScriptRealmError extends Error {
    readonly stage: 'create' | 'expose' | 'execute' | 'dispose';
    readonly realmId: ScriptRealmId;
    readonly url?: string;
    constructor(options: {
        readonly stage: ScriptRealmError['stage'];
        readonly realmId: ScriptRealmId;
        readonly message: string;
        readonly url?: string;
        readonly cause?: unknown;
    });
}
export interface ScriptRealmRegistryHost {
    installRealmRegistry(registry: ScriptRealmRegistry): () => void;
}
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        scriptRealms: ScriptRealmRegistry;
    }
}
export declare class ScriptRealmRegistry extends Service {
    private readonly factories;
    constructor(ctx: Context);
    register(name: string, factory: ScriptRealmFactory): () => Promise<void>;
    create(name: string, options: ScriptRealmCreateOptions): Promise<ScriptRealm>;
}
export default ScriptRealmRegistry;
