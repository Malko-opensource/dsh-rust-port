import { defineStore } from "../../../../../../ported/packages/client/store/src/index.ts";
const editorActions = {
    setDraft: (state, key, draft) => { state.drafts[key] = draft; },
    clearDraft: (state, key) => {
        state.drafts = Object.fromEntries(Object.entries(state.drafts).filter(([id]) => id !== key));
    },
};
export function createEditorStore() {
    return defineStore({
        init: () => ({ drafts: {} }),
        actions: editorActions,
    });
}
