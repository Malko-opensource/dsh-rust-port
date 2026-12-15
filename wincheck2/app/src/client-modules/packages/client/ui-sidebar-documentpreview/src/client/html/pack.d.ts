import type { HtmlBundle } from "../../../../../../../ported/packages/client/ui-sidebar-documentpreview/src/client/html/bootstrap.ts";
import type { DocumentFileBytes } from "../rpc.js";
export type ReadHtmlRelative = (reference: string, signal: AbortSignal) => Promise<DocumentFileBytes>;
export declare function packHtml(data: Uint8Array<ArrayBuffer>, readRelative: ReadHtmlRelative, signal: AbortSignal): Promise<HtmlBundle>;
