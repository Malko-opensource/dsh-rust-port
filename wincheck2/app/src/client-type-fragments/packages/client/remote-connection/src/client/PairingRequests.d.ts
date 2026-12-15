/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-modules/packages/client/resources/src/client/contract.js";
import type {} from "../../../../../../client-types/packages/client/ui-renderer/src/client/index.js";
import type {} from "../../../../../../gateway/declarations/vendor/cordis/src/events.js";
export {};
import type {} from "../../../../../../client-types/packages/client/ui-layout/src/client/index.js";
import type {} from "../../../../../../client-types/packages/client/remote-connection/src/client/pairing-resource.js";
/// <reference types="react" preserve="true" />
import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { PairingDecision, PairingRequestId } from "../../../../../../gateway/declarations/packages/client/remote-connection/src/types.js";
import type { ApprovalState } from "../../../../../../client-modules/packages/client/remote-connection/src/client/pairing-approval.js";
export {};
import type {} from "../../../../../../client-modules/packages/client/remote-connection/src/client/slots.js";
export interface PairingInjected {
    readonly hooks: {
        readonly approval: ObservableSnapshot<ApprovalState>;
    };
    /** @param id - selected request. @param decision - allow or deny. @returns after the operation settles. */
    decide: (id: PairingRequestId, decision: PairingDecision) => Promise<void>;
    /** Dismiss the latest approval outcome. */
    dismiss: () => void;
}
export {};
