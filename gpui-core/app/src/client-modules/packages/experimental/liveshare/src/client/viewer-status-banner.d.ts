import { type ViewerTranslate } from "./locales.js";
import type { ViewerStatus } from "../../../../../../ported/packages/experimental/liveshare/src/client/viewer-status.ts";
export type ViewerStatusAction = 'reload' | 'sign-in' | 'directory' | 'retry';
export interface ViewerStatusBanner {
    update(status: ViewerStatus): void;
    dispose(): void;
}
export declare function mountViewerStatusBanner(doc: Document, onAction: (action: ViewerStatusAction) => void, t: ViewerTranslate): ViewerStatusBanner;
