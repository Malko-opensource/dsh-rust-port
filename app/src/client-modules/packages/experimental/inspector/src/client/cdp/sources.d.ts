import type { ClientSourceCommand, ClientSourceError, ClientSourceResult, ClientSourcesCapability } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/bridge/messages/sources/index.js";
import type { RuntimeScriptKey } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/cdp/ids.js";
export declare function sourcesBridgeCapability(available: boolean): ClientSourcesCapability | undefined;
export interface ClientSourceAsset {
    readonly scriptKey: RuntimeScriptKey;
    readonly url: string;
    readonly hash: string;
    readonly sourceMapUrl?: string | undefined;
    readonly isModule?: boolean;
    loadSource(): Promise<string>;
    loadSourceMap?(): Promise<string | undefined>;
}
export declare class ClientSourceCatalogError extends Error {
    readonly code: ClientSourceError['code'];
    constructor(code: ClientSourceError['code'], message: string);
}
export declare class ClientSourceCatalog {
    private readonly assets;
    constructor(assets: readonly ClientSourceAsset[]);
    scriptKeyForUrl(url: string): RuntimeScriptKey | undefined;
    execute(command: ClientSourceCommand, maxContentBytes: number): Promise<ClientSourceResult>;
    private describe;
    private source;
    private sourceBytes;
    private sourceMapBytes;
}
export declare function discoverInspectorClientSourceCatalog(): ClientSourceCatalog | undefined;
