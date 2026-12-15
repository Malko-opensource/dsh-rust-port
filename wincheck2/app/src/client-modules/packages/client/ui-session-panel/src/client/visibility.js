import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export const PINNED_STORAGE_KEY = 'dsh.sessionPanel.pinned';
const NO_SESSIONS = new Map();
const NO_PROBES = new Map();
export function presentationOf(fits, visibility, sessionId) {
    if (fits)
        return visibility.pinned ? 'docked' : 'hidden';
    return visibility.overlay === sessionId ? 'overlay' : 'hidden';
}
export class SessionPanelState {
    pinned = createSnapshotStore(true, { persist: { name: PINNED_STORAGE_KEY } });
    overlay = createSnapshotStore(null);
    room = createSnapshotStore(NO_SESSIONS);
    fits = createSnapshotStore(NO_PROBES);
    owners = new Map();
    detachers = new Set();
    current = { pinned: this.pinned.getSnapshot() !== false, overlay: null };
    unfollow = () => { };
    visibility = {
        getSnapshot: () => {
            const pinned = this.pinned.getSnapshot() !== false;
            const overlay = this.overlay.getSnapshot();
            if (pinned !== this.current.pinned || overlay !== this.current.overlay)
                this.current = { pinned, overlay };
            return this.current;
        },
        subscribe: (listener) => {
            const offPinned = this.pinned.subscribe(listener);
            const offOverlay = this.overlay.subscribe(listener);
            return () => {
                offPinned();
                offOverlay();
            };
        },
    };
    dockable = this.room;
    probes = this.fits;
    createProbeRef(sessionId, probe) {
        let detach;
        return (element) => {
            detach?.();
            detach = element === null ? undefined : this.attach(sessionId, probe, element);
        };
    }
    toggle(sessionId) {
        const dockable = this.room.getSnapshot().get(sessionId);
        if (dockable === undefined)
            return;
        if (dockable) {
            this.pinned.set(!this.visibility.getSnapshot().pinned);
            this.setOverlay(null);
            return;
        }
        this.setOverlay(this.overlay.getSnapshot() === sessionId ? null : sessionId);
    }
    closeOverlay(sessionId) {
        if (this.overlay.getSnapshot() === sessionId)
            this.setOverlay(null);
    }
    dispose() {
        this.stopFollowing();
        for (const detach of [...this.detachers])
            detach();
    }
    stopFollowing() {
        this.unfollow();
        this.unfollow = () => { };
    }
    setOverlay(sessionId) {
        this.stopFollowing();
        this.overlay.set(sessionId);
        if (sessionId === null)
            return;
        const check = () => {
            if (this.room.getSnapshot().get(sessionId) !== false)
                this.closeOverlay(sessionId);
        };
        this.unfollow = this.room.subscribe(check);
    }
    attach(sessionId, probe, element) {
        this.report(sessionId, probe, false);
        const measure = (entries) => {
            for (const entry of entries)
                this.report(sessionId, probe, entry.contentRect.width >= 1);
        };
        const observer = typeof ResizeObserver === 'undefined' ? undefined : new ResizeObserver(measure);
        observer?.observe(element);
        const detach = () => {
            if (!this.detachers.delete(detach))
                return;
            observer?.disconnect();
            this.report(sessionId, probe, null);
        };
        this.detachers.add(detach);
        return detach;
    }
    report(sessionId, probe, dockable) {
        const fits = this.fits.getSnapshot();
        if (fits.get(probe) !== (dockable ?? undefined)) {
            const next = new Map(fits);
            if (dockable === null) {
                next.delete(probe);
                this.owners.delete(probe);
            }
            else {
                next.set(probe, dockable);
                this.owners.set(probe, sessionId);
            }
            this.fits.set(next);
        }
        let any;
        for (const [id, owner] of this.owners) {
            if (owner === sessionId)
                any = any === true || this.fits.getSnapshot().get(id) === true;
        }
        const room = this.room.getSnapshot();
        if (room.get(sessionId) === any)
            return;
        const next = new Map(room);
        if (any === undefined)
            next.delete(sessionId);
        else
            next.set(sessionId, any);
        this.room.set(next);
    }
}
