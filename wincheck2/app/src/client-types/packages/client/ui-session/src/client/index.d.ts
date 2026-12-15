/// <reference types="react" preserve="true" />
import type {} from "../../../ui-renderer/src/client/index.js";
import { Service, type Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { ISessions, SessionReference, SessionRetainInfo } from "../../../../../../client-modules/packages/api/session-controller/src/client/contract/sessions.js";
import type { SessionBinding, SessionListState } from "../../../../api/session-controller/src/client/sessions/service.js";
import type { SessionSnapshot } from "../../../../../../client-modules/packages/api/session-controller/src/client/contract/snapshot.js";
import type { UseProjection } from "../../../../api/session-controller/src/client/sessions/projection-store.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { AccessEffect } from "../../../../../../client-modules/packages/api/remote-access/src/client/when-allowed.js";
import type { RemoteEndpoint } from "../../../../api/remote-access/src/client/mount.js";
import type { HostObservable, KeyedStandardSource, SlotScopeAdapter, StandardSourceBinding } from "../../../../../../client-modules/packages/client/ui-slots/src/client/renderer.js";
import type { MaybeSnapshotSelectorHook, SnapshotSelectorHook } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
export type UseSessions = SnapshotSelectorHook<SessionListState>;
export type SessionSnapshotSelector = SnapshotSelectorHook<SessionSnapshot>;
export type UseSession = SessionSnapshotSelector;
export interface SessionPendingInteractionBase {
    readonly key: string;
    readonly kind: string;
    readonly sessionId: SessionId;
}
export interface SessionPendingInteractionMap {
}
export type SessionPendingInteraction = [
    keyof SessionPendingInteractionMap
] extends [never] ? SessionPendingInteractionBase : SessionPendingInteractionMap[keyof SessionPendingInteractionMap];
export interface UseSessionRetainInfo {
    (sessionId: SessionId): SessionRetainInfo | undefined;
    <Selected>(sessionId: SessionId, selector: (value: SessionRetainInfo | undefined) => Selected, equal?: (left: Selected, right: Selected) => boolean): Selected;
    <Selected>(selector: (value: SessionRetainInfo | undefined) => Selected, equal?: (left: Selected, right: Selected) => boolean): Selected;
}
export type PendingInteractionPublisher<T extends SessionPendingInteractionBase> = (interaction: T, delegate: () => Promise<void>) => () => void;
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface SlotScopeTargetMap {
        session: SessionReference;
    }
    interface GlobalStandardProps {
        useSessions: UseSessions;
        useSessionRetainInfo: UseSessionRetainInfo;
        useSessionAccess: (sessionId: SessionId, action: RemoteEndpoint) => boolean;
    }
    interface SessionStandardProps {
        useSession: SessionSnapshotSelector;
        sessionId: SessionId;
        useProjection: UseProjection;
        useAccess: (action: RemoteEndpoint) => boolean;
    }
    interface SessionMaybeStandardProps {
        useSession: MaybeSnapshotSelectorHook<SessionSnapshot>;
        sessionId: SessionId | undefined;
        useProjection: UseProjection;
        useAccess: (action: RemoteEndpoint) => boolean | undefined;
    }
}
declare module "../../../../api/session-controller/src/client/index.js" {
    interface SessionReferenceSourceMap {
        mainView: unknown;
    }
}
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        uiSession: UiSessionService;
    }
}
export interface UiSessionService extends UiSession {
}
type SessionSourceRoster = readonly string[] | undefined;
type SessionSourceRecord<Roster extends SessionSourceRoster, Value> = Roster extends readonly string[] ? Readonly<Record<Roster[number], Value>> : never;
export interface SessionSourceContribution<Hooks extends SessionSourceRoster = SessionSourceRoster, KeyedHooks extends SessionSourceRoster = SessionSourceRoster, Props extends SessionSourceRoster = SessionSourceRoster> {
    readonly hooks?: SessionSourceRecord<Hooks, HostObservable<unknown>>;
    readonly keyedHooks?: SessionSourceRecord<KeyedHooks, KeyedStandardSource>;
    readonly props?: SessionSourceRecord<Props, unknown>;
}
export interface SessionSourceDescriptor<Hooks extends SessionSourceRoster = SessionSourceRoster, KeyedHooks extends SessionSourceRoster = SessionSourceRoster, Props extends SessionSourceRoster = SessionSourceRoster> {
    readonly hooks?: Hooks;
    readonly keyedHooks?: KeyedHooks;
    readonly props?: Props;
    resolve(binding: SessionBinding): SessionSourceContribution<NoInfer<Hooks>, NoInfer<KeyedHooks>, NoInfer<Props>>;
}
export declare class UiSession extends Service {
    private readonly sessions;
    private readonly descriptors;
    private readonly bindings;
    private readonly absent;
    private readonly current;
    private readonly pendingDomains;
    private pendingSnapshot;
    private readonly pendingListeners;
    private mainRetainId;
    private disposeMainRetain;
    private active;
    readonly pendingInteractions: HostObservable<ReadonlyMap<SessionId, SessionPendingInteraction>>;
    readonly adapter: SlotScopeAdapter;
    constructor(ctx: Context, sessions: ISessions);
    bindingSource(reference: SessionReference | undefined): HostObservable<StandardSourceBinding>;
    whenAccess(sessionId: SessionId, action: RemoteEndpoint, callback: () => AccessEffect): () => void;
    provide<const Hooks extends SessionSourceRoster = undefined, const KeyedHooks extends SessionSourceRoster = undefined, const Props extends SessionSourceRoster = undefined>(descriptor: SessionSourceDescriptor<Hooks, KeyedHooks, Props>): () => void;
    registerPendingInteraction<T extends SessionPendingInteractionBase>(precedence: (interaction: T) => number): PendingInteractionPublisher<T>;
    private rebuildBindings;
    private sourceFor;
    private publishMain;
    private watchMainRetention;
    private publishPendingInteractions;
    private createMaterializedBinding;
    private materialize;
    private materializeAbsent;
}
export declare const inject: string[];
export declare function apply(ctx: Context): void;
export {};
