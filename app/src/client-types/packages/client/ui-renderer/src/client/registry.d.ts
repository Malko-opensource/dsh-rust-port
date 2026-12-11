import { Service } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import { SlotCore } from "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
import type { LiveCompositionNode, LocaleFace, OwnerOf, RegisterFactory, SlotMap, SlotRenderer, RootStandardSourceContribution, ScopedStandardSourceBinding, SlotScope, SlotScopeAdapter, SlotSpec, StoredFactory, StoredEntry } from "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface SlotMap {
        'root': {
            kind: 'single';
            scope: 'root';
            owner: RootOwnerProps;
        };
    }
}
export interface RootOwnerProps {
    children?: never;
}
type SlotInjectionEffect = (() => void) | Iterable<() => void, void, void>;
export declare class SlotRegistry extends Service {
    private readonly _core;
    private readonly _stores;
    private readonly _factoryStores;
    private readonly _storeScopeOwners;
    private _renderer;
    private _locale;
    private _host;
    private readonly _rootContributions;
    private readonly _rootListeners;
    private _rootBinding;
    private readonly _rootSource;
    private readonly _scopes;
    private _scopeRevision;
    private readonly _scopeListeners;
    private readonly _scopeRevisionSource;
    constructor(ctx: Context);
    readonly register: SlotCore['register'];
    readonly registerFactory: RegisterFactory;
    inject(key: keyof SlotMap & string, callback: () => SlotInjectionEffect): () => void;
    install(renderer: SlotRenderer): void;
    installLocale(face: LocaleFace): void;
    provideRoot(contribution: RootStandardSourceContribution): () => void;
    installScope(scope: Exclude<SlotScope, 'root' | 'session-maybe'>, adapter: SlotScopeAdapter): void;
    bindStoreScope(binding: Pick<ScopedStandardSourceBinding, 'key' | 'ctx'>): void;
    renderSlot<K extends keyof SlotMap & string>(key: K, owner: OwnerOf<K>): ReturnType<SlotRenderer['renderRoot']>;
    entries(key: keyof SlotMap & string): readonly StoredEntry[];
    entriesOfSlot(key: keyof SlotMap & string): readonly StoredEntry[];
    snapshot(root?: string): LiveCompositionNode[];
    onEntryError(fn: (key: string, registration: StoredEntry | StoredFactory, error: unknown, info: {
        abdicated: boolean;
    }) => void): () => void;
    spec<K extends keyof SlotMap & string>(key: K): SlotSpec<SlotMap[K]> | undefined;
    subscribe(key: keyof SlotMap & string, fn: () => void): () => void;
    getVersion(key: keyof SlotMap & string): number;
    private _register;
    private _registerFactory;
    private hostFace;
    private rebuildRootBinding;
    private publishScopeRevision;
    private resolveStore;
    private resolveFactoryStore;
    private retainFactoryOccurrence;
    private releaseStoreScope;
    private _acquire;
    private _release;
}
export {};
