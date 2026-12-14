/// <reference types="react" preserve="true" />
import type { ObservableSnapshot } from "../../../../../../../ported/packages/client/store/src/client/contract.ts";
import type {} from "../../../../../../../client-modules/packages/client/ui-chat/src/client/contract/slots.js";
import type {} from "../../../../../../../client-modules/packages/client/ui-chat/src/client/contract/snapshot.js";
export interface CompactionRowInjected {
    hooks: {
        compactionPreview: ObservableSnapshot<boolean>;
    };
    openCompaction: (seq: number, signal: AbortSignal) => Promise<string | null>;
}
export {};
