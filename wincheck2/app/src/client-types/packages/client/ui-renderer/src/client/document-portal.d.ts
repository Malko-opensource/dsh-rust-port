import { type FC, type ReactNode } from "../../../../../../presentation-types.js";
export interface DocumentPortalProps {
    readonly children?: ReactNode;
    readonly onKeyDown?: (event: KeyboardEvent) => void;
    readonly onKeyDownCapture?: (event: KeyboardEvent) => void;
}
export declare function createDocumentPortal(doc: Document): FC<DocumentPortalProps>;
