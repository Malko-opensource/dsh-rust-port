import { notifySubscribers } from "../../../../../../ported/packages/client/modules/src/client/notify.ts";
function sameRelease(left, right) {
    return left?.version === right?.version && left?.commit === right?.commit;
}
function describeRelease(release) {
    return release === undefined ? 'none' : JSON.stringify(release);
}
export class ReleaseChangeGate {
    page;
    change = {
        getSnapshot: () => this.snapshot,
        subscribe: (listener) => {
            this.listeners.add(listener);
            return () => { this.listeners.delete(listener); };
        },
    };
    snapshot;
    listeners = new Set();
    host;
    dismissed;
    constructor(page) {
        this.page = page;
        this.host = page;
    }
    get matches() {
        return sameRelease(this.host, this.page);
    }
    observe(release) {
        const previous = this.host;
        this.host = release;
        const quiet = this.matches || (this.dismissed !== undefined && sameRelease(release, this.dismissed.release));
        if (quiet) {
            if (this.snapshot !== undefined)
                this.publish(undefined);
        }
        else if (this.snapshot === undefined || !sameRelease(this.snapshot.host, release)) {
            console.warn(`client-modules: Host release changed from ${describeRelease(previous)} to ${describeRelease(release)}; plugin updates pause until this page reloads`);
            this.publish({ page: this.page, previous, host: release });
        }
        return this.matches;
    }
    dismiss() {
        if (this.snapshot === undefined)
            return;
        this.dismissed = { release: this.host };
        this.publish(undefined);
    }
    publish(snapshot) {
        this.snapshot = snapshot;
        notifySubscribers(this.listeners, 'release change');
    }
}
