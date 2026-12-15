import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { SessionPanelDockable, SessionPanelPresentation, SessionPanelProbes, SessionPanelVisibility } from "./slots.js";
export declare const PINNED_STORAGE_KEY = "dsh.sessionPanel.pinned";
export declare function presentationOf(fits: boolean, visibility: SessionPanelVisibility, sessionId: SessionId): SessionPanelPresentation | 'hidden';
export declare class SessionPanelState {
    private readonly pinned;
    private readonly overlay;
    private readonly room;
    private readonly fits;
    private readonly owners;
    private readonly detachers;
    private current;
    private unfollow;
    readonly visibility: ObservableSnapshot<SessionPanelVisibility>;
    readonly dockable: ObservableSnapshot<SessionPanelDockable>;
    readonly probes: ObservableSnapshot<SessionPanelProbes>;
    createProbeRef(sessionId: SessionId, probe: string): (element: HTMLElement | null) => void;
    toggle(sessionId: SessionId): void;
    closeOverlay(sessionId: SessionId): void;
    dispose(): void;
    private stopFollowing;
    private setOverlay;
    private attach;
    private report;
}
