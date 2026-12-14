import type {} from "../../../../../../gateway/declarations/packages/experimental/api-speech-to-text/src/__generated_remote_client__.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { SpeechCatalog } from "../../../../../../gateway/declarations/packages/experimental/api-speech-to-text/src/types.js";
export interface SpeechReadiness {
    readonly catalog: SpeechCatalog | null;
    readonly connected: boolean;
    readonly error: string | null;
}
export declare function observeReadiness(ctx: Context): {
    state: SnapshotStore<SpeechReadiness>;
    dispose: () => Promise<void>;
};
