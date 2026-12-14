import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import { WELCOME_NOTICE_ACK_FIELD, WELCOME_NOTICE_VERSION, } from "../../../../../../ported/packages/client/ui-settings-models/src/onboarding-copy.ts";
export function decodeWelcomeSection(section) {
    return typeof section === 'object' && section !== null && !Array.isArray(section)
        ? section
        : {};
}
function assertNever(_value) {
    throw new Error('unexpected welcome settings status');
}
export class WelcomeNoticeStore {
    scope;
    store = createSnapshotStore({
        status: 'idle', acknowledged: false, error: null,
    });
    saving = false;
    following;
    constructor(scope) {
        this.scope = scope;
    }
    load() {
        this.following ??= this.scope.subscribe(() => { this.derive(); });
        this.derive();
        return Promise.resolve();
    }
    async acknowledge() {
        this.saving = true;
        this.store.update((state) => { state.status = 'saving'; state.error = null; });
        try {
            await this.scope.set(WELCOME_NOTICE_ACK_FIELD, WELCOME_NOTICE_VERSION);
        }
        finally {
            this.saving = false;
        }
        this.derive();
        const { acknowledged } = this.store.getSnapshot();
        if (!acknowledged) {
            this.store.update((state) => {
                state.status = 'error';
                state.error = 'the acknowledgement did not persist';
            });
        }
        return acknowledged;
    }
    dispose() {
        this.following?.();
        this.following = undefined;
    }
    derive() {
        if (this.saving)
            return;
        const scope = this.scope.getSnapshot();
        switch (scope.status) {
            case 'loading':
                this.store.update((state) => { state.status = 'loading'; state.error = null; });
                return;
            case 'unavailable':
                this.store.update((state) => {
                    state.status = 'error';
                    state.acknowledged = false;
                    state.error = 'welcome acknowledgement settings are unavailable';
                });
                return;
            case 'ready': {
                const acknowledged = scope.value?.[WELCOME_NOTICE_ACK_FIELD] === WELCOME_NOTICE_VERSION;
                this.store.update((state) => {
                    state.status = 'ready';
                    state.acknowledged = acknowledged;
                    state.error = null;
                });
                return;
            }
            default: return assertNever(scope.status);
        }
    }
}
