import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { ForgeReadiness } from "../../../../../../client-types/packages/experimental/forge/src/types.js";
import type { RemoteResult } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
export type HostSignIn = ForgeReadiness | {
    readonly state: 'checking';
};
export type HostReadinessRead = (host: string, signal: AbortSignal) => Promise<RemoteResult<ForgeReadiness>>;
export declare class HostSignInStates {
    private readonly read;
    readonly states: SnapshotStore<ReadonlyMap<string, HostSignIn>>;
    private reads;
    constructor(read: HostReadinessRead);
    check(hosts: readonly string[], visibly: boolean): void;
    dispose(): void;
}
