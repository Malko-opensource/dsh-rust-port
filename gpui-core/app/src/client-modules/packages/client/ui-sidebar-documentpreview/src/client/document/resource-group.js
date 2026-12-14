export class ResourceGroup {
    resources;
    changed;
    members = new Map();
    constructor(resources, changed) {
        this.resources = resources;
        this.changed = changed;
    }
    add(address) {
        if (this.members.has(address))
            return;
        const source = this.resources.source(address);
        let previous;
        const observe = () => {
            const next = source.getSnapshot();
            if (next.status !== 'live' && next.status !== 'failed')
                return;
            const key = next.status === 'live' ? `live:${next.value?.version}` : `failed:${next.failure?.code}`;
            const changed = previous !== undefined && key !== previous;
            previous = key;
            if (changed)
                this.changed();
        };
        this.members.set(address, source.subscribe(observe));
        observe();
    }
    set(addresses) {
        const retained = new Set(addresses);
        for (const address of retained)
            this.add(address);
        for (const [address, release] of this.members) {
            if (retained.has(address))
                continue;
            this.members.delete(address);
            release();
        }
    }
    close() {
        this.set([]);
    }
}
