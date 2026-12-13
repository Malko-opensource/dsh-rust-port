import type { ConnectionHandle } from "../../../../../../gateway/declarations/packages/client/connection/src/client/index.js";
import type { ViewerTranslate } from "./locales.js";
export declare function reportViewerPluginWarning(document: Document, plugin: string, t: ViewerTranslate): void;
export declare function installViewerPluginWarnings(document: Document, t: ViewerTranslate): () => void;
export declare function installViewerRpcWarnings(connection: {
    readonly rpc?: ConnectionHandle['rpc'];
}, document: Document, t: ViewerTranslate): () => void;
