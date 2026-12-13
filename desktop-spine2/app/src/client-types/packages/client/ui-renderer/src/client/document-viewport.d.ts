import type { HostObservable } from "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
export interface DocumentViewport {
    readonly width: number;
    readonly height: number;
}
export declare function bindDocumentViewport(page: Document): () => DocumentViewport;
export declare function documentViewport(page: Document): HostObservable<DocumentViewport>;
