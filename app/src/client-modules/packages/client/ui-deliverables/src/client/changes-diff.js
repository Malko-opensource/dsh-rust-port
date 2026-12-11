import { changesDiffUrl, isChangesDiff } from "../changes.js";
import { HostReadStore } from "../../../../../../ported/packages/client/ui-deliverables/src/client/host-read-store.ts";
export class ChangesDiffStore extends HostReadStore {
    constructor() {
        super({
            loading: 'loading',
            failed: 'error',
            retryable: state => state === 'error',
            decode: async (response) => {
                if (response.status === 404)
                    return 'missing';
                if (!response.ok)
                    return 'error';
                const value = await response.json();
                return isChangesDiff(value) ? value : 'error';
            },
        });
    }
    load(sessionId, seq, index) {
        return this.loadUrl(changesDiffUrl(sessionId, seq, index));
    }
}
