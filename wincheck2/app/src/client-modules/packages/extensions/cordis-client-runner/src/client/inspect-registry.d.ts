import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { CordisInspectProviderManifest, CordisInspectQueryRequest, CordisInspectQueryResolution, CordisInspectRequestId, SessionId } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { JsonValue } from "../../../../../../gateway/declarations/packages/util/values/src/index.js";
export interface ClientCordisInspectQueryContext {
    signal: AbortSignal;
    sessionId: SessionId;
}
export interface ClientCordisInspectProviderRegistration {
    manifest: CordisInspectProviderManifest;
    query(method: string, input: JsonValue | undefined, context: ClientCordisInspectQueryContext): Promise<JsonValue>;
}
export interface ClientCordisInspectHost {
    sync(providers: readonly CordisInspectProviderManifest[]): Promise<void>;
    resolve(sessionId: SessionId, requestId: CordisInspectRequestId, resolution: CordisInspectQueryResolution): Promise<void>;
}
export declare class ClientCordisInspectRegistry {
    private readonly host;
    private readonly providers;
    private readonly active;
    private publishQueued;
    private syncChain;
    constructor(host: ClientCordisInspectHost);
    register(registration: ClientCordisInspectProviderRegistration): () => void;
    publish(): void;
    query(request: CordisInspectQueryRequest): Promise<void>;
    close(requestId: CordisInspectRequestId): void;
}
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        cordisInspect: ClientCordisInspectRegistry;
    }
}
export declare function provideClientCordisInspect(ctx: Context, registry: ClientCordisInspectRegistry): void;
