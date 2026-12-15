export const ISOLATED_REALM_PROVIDER_ROWS = [
    '@deepseek-ai/dsh-client-script-realm',
    '@deepseek-ai/dsh-client-script-realm-iframe',
];
export class PackageRealms {
    main;
    bindings;
    places = new Map();
    disposals = new Set();
    registry;
    closed = false;
    constructor(main, bindings) {
        this.main = main;
        this.bindings = bindings;
    }
    installRealmRegistry = (registry) => {
        this.registry = registry;
        return () => {
            if (this.registry === registry)
                this.registry = undefined;
        };
    };
    registered(id) {
        if (!this.closed && !this.places.has(id))
            this.places.set(id, 'main');
    }
    async execute(row, url) {
        if (this.closed)
            throw new Error('client-modules: package Realms are disposed');
        const { id } = row;
        let place = this.places.get(id);
        if (place === undefined) {
            place = row.isolation.script ? 'iframe' : 'main';
            this.places.set(id, place);
        }
        if (place === 'main')
            return this.main.execute({ url });
        const frame = place === 'iframe' ? this.open(id) : place;
        const realm = await frame.ready;
        await realm.execute({ url });
    }
    open(id) {
        const controller = new AbortController();
        const { signal } = controller;
        const acquired = this.create({ id: id, signal });
        const ready = acquired.then(async (realm) => {
            signal.throwIfAborted();
            await realm.expose(this.bindings);
            signal.throwIfAborted();
            return realm;
        });
        const close = () => {
            controller.abort(new Error('client-modules: package iframe closed'));
            const disposal = acquired.then(realm => realm.dispose(), () => { });
            this.disposals.add(disposal);
            disposal.then(() => { this.disposals.delete(disposal); }, (error) => {
                console.error(`client-modules: could not dispose isolated Realm ${id}`, error);
            });
        };
        const frame = { ready, close };
        this.places.set(id, frame);
        ready.catch(() => {
            if (this.places.get(id) !== frame)
                return;
            this.places.set(id, 'iframe');
            close();
        });
        return frame;
    }
    async create(options) {
        const registry = this.registry;
        if (!registry)
            throw new Error(`client-modules: script isolation needs the ${ISOLATED_REALM_PROVIDER_ROWS.join(' and ')} entries, and the Realm registry is not active`);
        return await registry.create('iframe', options);
    }
    evict(id) {
        const place = this.places.get(id);
        this.places.delete(id);
        if (typeof place === 'object')
            place.close();
    }
    async dispose() {
        this.closed = true;
        for (const id of this.places.keys())
            this.evict(id);
        const results = await Promise.allSettled(this.disposals);
        const failures = [];
        for (const result of results)
            if (result.status === 'rejected')
                failures.push(result.reason);
        if (failures.length)
            throw new AggregateError(failures, 'client-modules: isolated Realm disposal failed');
    }
}
