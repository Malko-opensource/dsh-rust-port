import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export class HostSignInStates {
    read;
    states = createSnapshotStore(new Map());
    reads = new AbortController();
    constructor(read) {
        this.read = read;
    }
    check(hosts, visibly) {
        this.reads.abort();
        const reads = new AbortController();
        this.reads = reads;
        const known = this.states.getSnapshot();
        this.states.set(new Map(hosts.map(host => [host, visibly ? { state: 'checking' } : known.get(host) ?? { state: 'checking' }])));
        for (const host of hosts) {
            void this.read(host, reads.signal).then((result) => {
                if (reads.signal.aborted)
                    return;
                const readiness = result.ok ? result.value : { state: 'unavailable', message: result.error.message, signIn: null };
                this.states.set(new Map(this.states.getSnapshot()).set(host, readiness));
            });
        }
    }
    dispose() { this.reads.abort(); }
}
