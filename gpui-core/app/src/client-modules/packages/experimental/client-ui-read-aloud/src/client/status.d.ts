import type {} from "../../../../../../gateway/declarations/packages/experimental/read-aloud/src/__generated_remote_client__.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { ReadAloudStatus } from "../../../../../../gateway/declarations/packages/experimental/read-aloud/src/types.js";
export type StatusStore = SnapshotStore<ReadAloudStatus>;
export declare function observeStatus(ctx: Context): {
    state: StatusStore;
    dispose: () => Promise<void>;
};
