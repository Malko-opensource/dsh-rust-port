import type { ConfigForm } from "../../../../../../client-types/packages/client/ui-settings/src/client/index.js";
import { type ChatSettings, type PerformanceUsageMode } from "../chat-settings.js";
export declare class PerformanceUsagePolicy {
    private readonly host;
    private readonly unsubscribe;
    readonly mode: import("../../../../../../ported/packages/client/store/src/index.ts").SnapshotStore<"compact" | "detailed">;
    constructor(host: ConfigForm<ChatSettings>);
    dispose(): void;
    setMode(mode: PerformanceUsageMode): void;
}
