import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { ArbitrateKey, ArbitrateOutcome, CommandClaim, PickOutcome, ReferenceInsert } from "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { MenuState, TriggerHit } from "../core/contract.js";
import type { InputTriggerCrumb, InputTriggerSource, PickAction, SubmitEnvelope, TriggerChar, TriggerGuard } from "../types.js";
export interface SourceRoster {
    sources(trigger: string): readonly InputTriggerSource[];
    all(): readonly InputTriggerSource[];
}
export interface InputTriggerControllerDeps {
    actx: ClientContext;
    sessionId: SessionId;
    roster: SourceRoster;
}
export declare class InputTriggerController {
    private readonly deps;
    readonly menu: SnapshotStore<MenuState>;
    readonly launcher: SnapshotStore<string | null>;
    readonly headers: SnapshotStore<ReadonlyMap<string, readonly InputTriggerCrumb[]>>;
    readonly lexicon: SnapshotStore<ReadonlyMap<TriggerChar, readonly string[]>>;
    private hit;
    private dismissed;
    private drilled;
    private fetch;
    private disposed;
    private readonly lexiconOffs;
    constructor(deps: InputTriggerControllerDeps);
    track(draft: string, caret: number, guard: TriggerGuard, draftRev: number): void;
    toggleSource(source: string, hit: TriggerHit): void;
    pick(source: string, index: number, action?: PickAction): void;
    pickCrumb(source: string, index: number): void;
    hover(source: string, index: number): void;
    arbitrate(key: ArbitrateKey, composing: boolean): ArbitrateOutcome;
    onSpace(): boolean;
    serializeReference(source: string, ref: string, signal: AbortSignal): Promise<string>;
    openReference(source: string | undefined, reference: Pick<ReferenceInsert, 'ref' | 'appearance'>): boolean;
    adjudicate(line: string, signal: AbortSignal, envelope: SubmitEnvelope): Promise<PickOutcome>;
    resolveClaim(token: string, signal: AbortSignal): Promise<CommandClaim | undefined>;
    sourceRemoved(source: InputTriggerSource): void;
    sourceAdded(source: InputTriggerSource): void;
    dismiss(): void;
    refreshOpenMenu(): void;
    dispose(): void;
    private project;
    private execute;
    private refreshLexicon;
    private watchLexicon;
    private fetchCandidates;
    private stopFetch;
    private settle;
    private refreshHeaders;
    private setHeaders;
    private rememberDismissed;
    private clearLauncher;
    private reduce;
}
