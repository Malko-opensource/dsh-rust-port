import { type SnapshotStore } from "../../../../../../../ported/packages/client/store/src/index.ts";
import type { SessionId } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { ComposerBlock, ComposerBlocks } from "../contract/composer-blocks.js";
export declare class ComposerBlockRegistry implements ComposerBlocks {
    private readonly stores;
    set(sessionId: SessionId, block: ComposerBlock | undefined): void;
    storeFor(sessionId: SessionId): SnapshotStore<ComposerBlock | undefined>;
    forget(sessionId: SessionId): void;
}
