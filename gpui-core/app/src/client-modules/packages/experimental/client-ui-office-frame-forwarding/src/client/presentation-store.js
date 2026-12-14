import { defineStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export function createPresentationStore() {
    return defineStore({
        init: () => ({ byTab: {} }),
        actions: {
            present(state, tab, action) { state.byTab[tab] = action; },
            retire(state, tab, play) {
                if (state.byTab[tab]?.play !== play)
                    return;
                const { [tab]: _retired, ...remaining } = state.byTab;
                state.byTab = remaining;
            },
        },
    });
}
