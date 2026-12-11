import { type SnapshotStore } from "../../../../../../../ported/packages/client/store/src/index.ts";
import type { ConfigForm } from "../../../../../../../client-types/packages/client/ui-settings/src/client/index.js";
import type { BusyEnterBehavior, ComposerSubmitGesture, InputSubmitMode } from "../contract/composer-submission.js";
import type { ConversationSettings } from "../../submission-settings.js";
export { DEFAULT_BUSY_ENTER_BEHAVIOR } from "../../submission-settings.js";
export declare function resolveSubmitMode(preferred: BusyEnterBehavior, running: boolean, gesture: ComposerSubmitGesture, steeringAvailable: boolean): InputSubmitMode;
export declare class ComposerSubmissionPolicy {
    readonly busyEnter: SnapshotStore<BusyEnterBehavior>;
    private readonly unsubscribe;
    private readonly host;
    constructor(host?: ConfigForm<ConversationSettings>);
    dispose(): void;
    setBusyEnter(behavior: BusyEnterBehavior): void;
    private adopt;
}
