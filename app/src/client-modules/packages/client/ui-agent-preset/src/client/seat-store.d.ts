import type {} from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type {} from "../../../../../../gateway/declarations/packages/preset/agent-preset-registry/src/types.js";
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { SessionSummary } from "../../../../../../client-types/packages/api/session-controller/src/client/sessions/service.js";
import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { AgentPresetOption } from "./settings-store.js";
export interface AgentPresetSeatState {
    options: readonly AgentPresetOption[];
    current: string;
    error: string | {
        readonly preset: AgentPresetOption;
        readonly reason: string;
    } | null;
    busy: boolean;
    introduce: boolean;
}
export interface AgentPresetStage {
    id: string | undefined;
    introduce: boolean;
}
export type AgentPresetApplyOutcome = {
    readonly kind: 'applied' | 'staged' | 'unchanged';
} | {
    readonly kind: 'refused';
    readonly reason: string;
};
export declare class AgentPresetSeatController {
    private readonly ctx;
    private readonly currentSession;
    private readonly staged;
    readonly store: SnapshotStore<AgentPresetSeatState>;
    private fallback;
    private loadGeneration;
    private pendingSelection;
    constructor(ctx: ClientContext, currentSession: () => Pick<SessionSummary, 'id' | 'blank' | 'projectionValues'> | undefined, staged?: AgentPresetStage);
    private set;
    private clearStage;
    load(): Promise<void>;
    select(id: string): Promise<AgentPresetApplyOutcome>;
    stage(id: string, introduce?: boolean): void;
    dismissRefusal(refusal: AgentPresetSeatState['error']): void;
    blankSessionId(): SessionSummary['id'] | undefined;
    syncBlankSession(expectedSessionId: SessionSummary['id'], id: string): Promise<string | undefined>;
    introduced(): void;
    apply(): Promise<AgentPresetApplyOutcome>;
}
