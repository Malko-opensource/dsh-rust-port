import { defineStore } from "../../../../../../../ported/packages/client/store/src/index.ts";
import { FIT_WIDTH } from "./types.js";
export function createZoomStore() {
    return defineStore({
        init: () => ({ byTab: {} }),
        actions: {
            zoom: (draft, tabId, preference) => { draft.byTab[tabId] = preference; },
            forget: (draft, tabId) => {
                const { [tabId]: _closed, ...remaining } = draft.byTab;
                draft.byTab = remaining;
            },
        },
    });
}
export const DEFAULT_ZOOM = FIT_WIDTH;
