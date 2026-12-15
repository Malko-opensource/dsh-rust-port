import { defineStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export function storedTurnProcessEntry(state, turn) {
    return state.turnProcesses.find(entry => entry.turn === turn);
}
export function turnProcessOpen(state, spec, defaultOpen) {
    const stored = storedTurnProcessEntry(state, spec.turn);
    if (stored === undefined || stored.answerStep !== (spec.answerStep ?? 0))
        return defaultOpen;
    return stored.collapsed !== true;
}
export function createChatStore() {
    return defineStore({
        init: () => ({ turnProcesses: [] }),
        actions: {
            setTurnProcessOpen: (draft, turn, answerStep, open) => {
                const index = draft.turnProcesses.findIndex(entry => entry.turn === turn);
                const next = (open ? { turn, answerStep } : { turn, answerStep, collapsed: true });
                if (index < 0)
                    draft.turnProcesses.push(next);
                else
                    draft.turnProcesses[index] = next;
            },
        },
    });
}
