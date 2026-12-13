import type { RemoteResult } from "../../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { DocumentFileBytes } from "../rpc.js";
import type { ReadHtmlRelative } from "./pack.js";
export type ReadHtmlRelated = (address: string, relativePath: string, signal: AbortSignal) => Promise<RemoteResult<DocumentFileBytes>>;
export declare function createReadHtmlRelative(readRelated: ReadHtmlRelated, address: string, lifetime: AbortSignal, addResource: (address: string) => void): ReadHtmlRelative;
