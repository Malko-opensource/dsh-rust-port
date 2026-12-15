import type { ShortcutCatalogEntry } from "../../../../../../../client-types/packages/client/shortcuts/src/client/index.js";
export declare function bindInspectorKeyboard(frame: HTMLIFrameElement, readBinding: () => ShortcutCatalogEntry['binding'] | undefined): () => void;
