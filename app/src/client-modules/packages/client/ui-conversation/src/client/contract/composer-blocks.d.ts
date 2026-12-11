import type { SnapshotStore } from "../../../../../../../ported/packages/client/store/src/index.ts";
import type { SessionId } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
export interface ComposerBlock {
    readonly reason: string;
}
export interface ComposerBlocks {
    set(sessionId: SessionId, block: ComposerBlock | undefined): void;
    storeFor(sessionId: SessionId): SnapshotStore<ComposerBlock | undefined>;
    forget(sessionId: SessionId): void;
}
