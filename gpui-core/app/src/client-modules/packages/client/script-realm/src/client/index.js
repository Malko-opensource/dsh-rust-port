import { Service } from "../../../../../../ported/vendor/cordis/src/index.js";
export class ScriptRealmError extends Error {
    stage;
    realmId;
    url;
    constructor(options) {
        super(options.message, { cause: options.cause });
        this.name = 'ScriptRealmError';
        this.stage = options.stage;
        this.realmId = options.realmId;
        if (options.url !== undefined)
            this.url = options.url;
    }
}
export class ScriptRealmRegistry extends Service {
    factories = new Map();
    constructor(ctx) {
        super(ctx, 'scriptRealms');
        const loader = ctx.get('loader');
        const modules = loader?.internal;
        if (modules?.installRealmRegistry)
            ctx.effect(() => modules.installRealmRegistry(this));
    }
    register(name, factory) {
        return this.ctx.effect(() => {
            if (this.factories.has(name))
                throw new Error(`script-realms: provider ${JSON.stringify(name)} is already registered`);
            this.factories.set(name, factory);
            return () => {
                this.factories.delete(name);
            };
        }, `scriptRealms.register(${JSON.stringify(name)})`);
    }
    async create(name, options) {
        const factory = this.factories.get(name);
        if (factory === undefined) {
            throw new ScriptRealmError({ stage: 'create', realmId: options.id,
                message: `script-realms: provider ${JSON.stringify(name)} is not registered` });
        }
        options.signal.throwIfAborted();
        return await factory.create(options);
    }
}
export default ScriptRealmRegistry;
