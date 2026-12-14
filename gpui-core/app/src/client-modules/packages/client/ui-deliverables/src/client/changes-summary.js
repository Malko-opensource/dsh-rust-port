import { changesSummaryUrl, isChangesSummary } from "../changes.js";
import { HostReadStore } from "../../../../../../ported/packages/client/ui-deliverables/src/client/host-read-store.ts";
export class ChangesSummaryStore extends HostReadStore {
    constructor() {
        super({
            loading: 'loading',
            failed: 'missing',
            retryable: () => false,
            decode: async (response) => {
                if (!response.ok)
                    return 'missing';
                const value = await response.json();
                return isChangesSummary(value) ? value : 'missing';
            },
        });
    }
    load(sessionId, seq) {
        return this.loadUrl(changesSummaryUrl(sessionId, seq));
    }
}
