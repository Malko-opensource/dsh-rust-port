type NativeSlotContent = import("svelte").Snippet | string | number | bigint | boolean | null | undefined | Iterable<NativeSlotContent> | PromiseLike<NativeSlotContent>;
import type { BoundActions, HandleOf, PropsStore, SnapshotSelectorHook, StoreDecl } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { HostObservable, KeyedStandardSource } from "./renderer.js";
export * from "../../../../../../ported/packages/client/ui-slots/src/client/store.ts";
export * from "./renderer.js";
export interface SlotMap {
}
export interface SlotFactoryMap {
}
export interface LocaleNamespaceMap {
}
export interface ResourceProtocolMap {
}
export type Translate<K extends string = string> = (key: K, params?: Record<string, unknown>) => string;
export type CommonKeyOf = LocaleNamespaceMap extends {
    common: infer C;
} ? C & string : never;
export type LocaleKeysOf<N extends keyof LocaleNamespaceMap & string> = (LocaleNamespaceMap[N] & string) | CommonKeyOf;
export type TranslateNS<N extends keyof LocaleNamespaceMap & string> = Translate<LocaleKeysOf<N>>;
export type LocaleDictOf<N extends keyof LocaleNamespaceMap & string> = Record<LocaleNamespaceMap[N] & string, string>;
export type PropsLocale<N> = N extends keyof LocaleNamespaceMap & string ? {
    t: TranslateNS<N>;
} : object;
export type SlotKind = 'single' | 'list' | 'keyed' | 'chain' | 'hoc';
export type SlotScope = 'root' | 'session-maybe' | 'session';
export interface SlotScopeTargetMap {
}
export interface SlotEntryDef {
    kind: SlotKind;
    scope: SlotScope;
    inline?: true;
    owner?: object;
    keyProps?: Record<string, object>;
    hookContext?: unknown;
    inject?: object;
}
export interface FactoryLocalSlotDef {
    scope: SlotScope;
    props?: object;
}
export interface SlotFactoryDef {
    scope: SlotScope;
    props?: object;
    children?: ChildrenDecl;
    store?: StoreDecl;
    inject?: object;
    locale?: keyof LocaleNamespaceMap & string;
    slots?: Record<string, FactoryLocalSlotDef>;
}
export type SlotSpec<E extends SlotEntryDef> = {
    kind: E['kind'];
    scope: E['scope'];
    inline?: true;
} & ('inject' extends keyof E ? E extends {
    inject: infer Injected extends object;
} ? {
    inject: Injected;
} : {
    inject?: object;
} : {
    inject?: never;
});
export type ChildrenDecl = {
    [P in keyof SlotMap & string]?: SlotSpec<SlotMap[P]>;
};
export type OwnerOf<K extends keyof SlotMap & string> = SlotMap[K] extends {
    owner: infer O extends object;
} ? O : object;
export type EntryKeyOf<K extends keyof SlotMap & string> = SlotMap[K] extends {
    kind: 'keyed';
    keyProps: infer P extends object;
} ? keyof P & string : string;
export type KeyPropsOf<K extends keyof SlotMap & string, EntryKey extends EntryKeyOf<K>> = SlotMap[K] extends {
    kind: 'keyed';
    keyProps: infer P extends object;
} ? EntryKey extends keyof P ? P[EntryKey] extends object ? P[EntryKey] : never : never : object;
export type HookContextOf<K extends keyof SlotMap & string> = SlotMap[K] extends {
    hookContext: infer Context;
} ? Context : never;
export type SlotInjectOf<K extends keyof SlotMap & string> = SlotMap[K] extends {
    inject: infer Injected extends object;
} ? Injected : object;
export type ScopeOf<K extends keyof SlotMap & string> = SlotMap[K]['scope'];
export interface SessionStandardProps {
}
export interface SessionMaybeStandardProps {
}
export interface GlobalStandardProps {
}
export type SessionIdOf = SessionStandardProps extends {
    sessionId: infer S;
} ? S : string;
export type ScopeStandardProps<S extends SlotScope> = (S extends 'session' ? SessionStandardProps : S extends 'session-maybe' ? SessionMaybeStandardProps : object) & GlobalStandardProps;
export type PropsRuntime<K extends keyof SlotMap & string, EntryKey extends EntryKeyOf<K> = EntryKeyOf<K>> = OwnerOf<K> & KeyPropsOf<K, EntryKey> & SlotInjectFace<SlotInjectOf<K>> & ScopeStandardProps<ScopeOf<K>>;
export interface RenderOpts<EntryKey extends string = string> {
    entryKey?: EntryKey;
    only?: string;
    fallback?: NativeSlotContent;
    hookContext?: unknown;
}
export interface ChainRenderOpts {
    fallback?: NativeSlotContent;
    fallbackOnly?: boolean;
    overlay?: boolean;
}
export interface HocRenderOpts<EntryKey extends string = string> {
    children?: NativeSlotContent;
    entryKey?: EntryKey;
}
export type ChainSelect<O extends object, M> = (owner: O) => M | null;
export type ChainKeysOf<S extends keyof SlotMap & string> = S extends unknown ? (SlotMap[S]['kind'] extends 'chain' ? S : never) : never;
export type HocKeysOf<S extends keyof SlotMap & string> = S extends unknown ? (SlotMap[S]['kind'] extends 'hoc' ? S : never) : never;
type ContextualKeysOf<S extends keyof SlotMap & string> = S extends unknown ? (SlotMap[S] extends {
    hookContext: unknown;
} ? S : never) : never;
type OrdinaryKeysOf<S extends keyof SlotMap & string> = Exclude<S, ContextualKeysOf<S> | HocKeysOf<S>>;
type RenderSlotFn<S extends keyof SlotMap & string> = ([HocKeysOf<S>] extends [never] ? object : {
    <K extends HocKeysOf<S>>(key: K, owner: OwnerOf<K>, opts?: HocRenderOpts<EntryKeyOf<K>>): { slotKey: typeof key; ownerProps: typeof owner; opts: typeof opts; declaredInline: boolean; moduleName: string };
}) & ([Exclude<ContextualKeysOf<S>, HocKeysOf<S>>] extends [never] ? object : {
    <K extends Exclude<ContextualKeysOf<S>, HocKeysOf<S>>, EntryKey extends EntryKeyOf<K> = EntryKeyOf<K>>(key: K, owner: OwnerOf<K> & KeyPropsOf<K, NoInfer<EntryKey>>, opts: RenderOpts<EntryKey> & {
        hookContext: HookContextOf<K>;
    }): { slotKey: typeof key; ownerProps: typeof owner; opts: typeof opts; declaredInline: boolean; moduleName: string };
}) & ([OrdinaryKeysOf<S>] extends [never] ? object : {
    <K extends OrdinaryKeysOf<S>, EntryKey extends EntryKeyOf<K> = EntryKeyOf<K>>(key: K, owner: OwnerOf<K> & KeyPropsOf<K, NoInfer<EntryKey>>, opts?: Omit<RenderOpts<EntryKey>, 'hookContext'>): { slotKey: typeof key; ownerProps: typeof owner; opts: typeof opts; declaredInline: boolean; moduleName: string };
});
export type MatchedShare<E extends SlotEntryDef, M> = E['kind'] extends 'chain' ? {
    matched: M;
} : object;
export type HocShare<E extends SlotEntryDef> = E['kind'] extends 'hoc' ? {
    children: import("svelte").Snippet;
} : object;
export interface SessionAreaProps {
    readonly session?: SlotScopeTargetMap[keyof SlotScopeTargetMap & 'session'] | undefined;
    empty?: (() => NativeSlotContent) | undefined;
    children: NativeSlotContent;
}
export type SessionProviderComponent = import("svelte").Component<SessionAreaProps>;
export type PropsRenderSlots<S extends keyof SlotMap & string> = {
    renderSlot: RenderSlotFn<Exclude<S, ChainKeysOf<S>>>;
    readonly __renders?: ((key: S) => void) | undefined;
} & ([ChainKeysOf<S>] extends [never] ? object : {
    renderSlotChain: <K extends ChainKeysOf<S>>(key: K, owner: OwnerOf<K>, opts?: ChainRenderOpts) => { slotKey: typeof key; ownerProps: typeof owner; opts: typeof opts; declaredInline: boolean; moduleName: string };
}) & ([Extract<ScopeOf<S>, 'session' | 'session-maybe'>] extends [never] ? object : {
    SessionProvider: SessionProviderComponent;
});
export type SlotComponent<P> = (internals: Parameters<import("svelte").Component>[0], props: P) => ReturnType<import("svelte").Component>;
type FactoryDefOf<F extends keyof SlotFactoryMap & string> = SlotFactoryMap[F] & SlotFactoryDef;
type FactoryInputPropsOf<F extends keyof SlotFactoryMap & string> = SlotFactoryMap[F] extends {
    props: infer P extends object;
} ? P : object;
type FactoryChildrenOf<F extends keyof SlotFactoryMap & string> = SlotFactoryMap[F] extends {
    children: infer D extends Record<string, unknown>;
} ? D : Record<never, never>;
type FactoryStoreOf<F extends keyof SlotFactoryMap & string> = SlotFactoryMap[F] extends {
    store: infer H extends StoreDecl;
} ? HandleOf<H> : undefined;
type FactoryInjectOf<F extends keyof SlotFactoryMap & string> = SlotFactoryMap[F] extends {
    inject: infer I extends object;
} ? I : object;
type FactoryLocaleOf<F extends keyof SlotFactoryMap & string> = SlotFactoryMap[F] extends {
    locale: infer N extends keyof LocaleNamespaceMap & string;
} ? N : undefined;
type FactoryLocalSlotsOf<F extends keyof SlotFactoryMap & string> = SlotFactoryMap[F] extends {
    slots: infer S extends Record<string, FactoryLocalSlotDef>;
} ? S : Record<never, never>;
type FactoryLocalNameOf<F extends keyof SlotFactoryMap & string> = keyof FactoryLocalSlotsOf<F> & string;
type FactoryLocalDefOf<F extends keyof SlotFactoryMap & string, N extends FactoryLocalNameOf<F>> = FactoryLocalSlotsOf<F>[N] & FactoryLocalSlotDef;
type FactoryLocalInputPropsOf<F extends keyof SlotFactoryMap & string, N extends FactoryLocalNameOf<F>> = FactoryLocalDefOf<F, N> extends {
    props: infer P extends object;
} ? P : object;
type FactoryRenderPropsOf<F extends keyof SlotFactoryMap & string> = [
    keyof FactoryChildrenOf<F> & keyof SlotMap & string
] extends [never] ? object : PropsRenderSlots<keyof FactoryChildrenOf<F> & keyof SlotMap & string>;
export type FactoryRegistrationPropsOf<F extends keyof SlotFactoryMap & string> = FactoryRenderPropsOf<F> & PropsStore<FactoryStoreOf<F>> & InjectFace<FactoryInjectOf<F>> & PropsLocale<FactoryLocaleOf<F>> & PropsRenderFactories;
export type FactoryComponentPropsOf<F extends keyof SlotFactoryMap & string> = FactoryInputPropsOf<F> & FactoryRegistrationPropsOf<F> & ScopeStandardProps<FactoryDefOf<F>['scope']> & {
    useFactorySlot: UseFactorySlot<F>;
};
export type FactoryLocalComponentPropsOf<F extends keyof SlotFactoryMap & string, N extends FactoryLocalNameOf<F>> = FactoryLocalInputPropsOf<F, N> & FactoryRegistrationPropsOf<F> & ScopeStandardProps<FactoryLocalDefOf<F, N>['scope']>;
export type FactoryLocalComponent<F extends keyof SlotFactoryMap & string, N extends FactoryLocalNameOf<F>> = SlotComponent<FactoryLocalComponentPropsOf<F, N>>;
export type UseFactorySlot<F extends keyof SlotFactoryMap & string> = <N extends FactoryLocalNameOf<F>>(name: N, fallback: FactoryLocalComponent<F, N>) => SlotComponent<FactoryLocalInputPropsOf<F, N>>;
export type RenderFactorySlot = <F extends keyof SlotFactoryMap & string>(name: F, props: FactoryInputPropsOf<F>, options?: {
    slots?: Partial<{
        [N in FactoryLocalNameOf<F>]: FactoryLocalComponent<F, N>;
    }>;
    fallback?: NativeSlotContent;
}) => { name: typeof name; inputProps: typeof props; slots: NonNullable<typeof options>["slots"]; fallback: NonNullable<typeof options>["fallback"]; caller: object };
export interface PropsRenderFactories {
    renderFactorySlot: RenderFactorySlot;
}
export type HooksSources = Record<string, HostObservable<unknown>>;
export type KeyedHooksSources = Record<string, KeyedStandardSource>;
export type KeyedSnapshotSelectorHook<Snapshot> = {
    (key: string): Snapshot | undefined;
    <Selected>(key: string, selector: (value: Snapshot | undefined) => Selected, equal?: (left: Selected, right: Selected) => boolean): Selected;
};
export type StandardPropsOf<K extends keyof SlotMap & string> = (ScopeOf<K> extends 'session' ? SessionStandardProps : ScopeOf<K> extends 'session-maybe' ? SessionMaybeStandardProps : object) & GlobalStandardProps;
export type SlotHookFactory<K extends keyof SlotMap & string, Hook extends (...args: never[]) => unknown> = (standard: StandardPropsOf<K>, hookContext: HookContextOf<K>) => Hook;
type BoundHookOf<Definition> = Definition extends HostObservable<infer Snapshot> ? SnapshotSelectorHook<Snapshot> : Definition extends (...args: never[]) => infer Hook ? Hook extends (...args: never[]) => unknown ? Hook : never : never;
export type PropsSlotHooks<HS extends object> = {
    [N in keyof HS & string as `use${Capitalize<N>}`]: BoundHookOf<HS[N]>;
};
export type SlotInjectFace<I extends object> = I extends {
    hooks: infer HS extends object;
} ? Omit<I, 'hooks'> & PropsSlotHooks<HS> : I;
export type PropsHooks<HS extends HooksSources> = {
    [N in keyof HS & string as `use${Capitalize<N>}`]: SnapshotSelectorHook<HS[N] extends HostObservable<infer T> ? T : never>;
};
export type PropsKeyedHooks<HS extends KeyedHooksSources> = {
    [N in keyof HS & string as `use${Capitalize<N>}`]: KeyedSnapshotSelectorHook<HS[N] extends (key: string) => HostObservable<infer T> | undefined ? T : never>;
};
export type InjectFace<I extends object> = I extends {
    hooks: infer HS extends HooksSources;
} ? I extends {
    keyedHooks: infer KS extends KeyedHooksSources;
} ? Omit<I, 'hooks' | 'keyedHooks'> & PropsHooks<HS> & PropsKeyedHooks<KS> : Omit<I, 'hooks'> & PropsHooks<HS> : I extends {
    keyedHooks: infer KS extends KeyedHooksSources;
} ? Omit<I, 'keyedHooks'> & PropsKeyedHooks<KS> : I;
export type ComposedProps<K extends keyof SlotMap & string, EntryKey extends EntryKeyOf<K>, S extends keyof SlotMap & string, H, I extends object, M = never, N = undefined> = PropsRuntime<K, EntryKey> & PropsRenderSlots<S> & PropsRenderFactories & PropsStore<H> & InjectFace<I> & MatchedShare<SlotMap[K], M> & HocShare<SlotMap[K]> & PropsLocale<N>;
export type InjectParams<K extends keyof SlotMap & string, H> = ScopeOf<K> extends 'session' ? ([H] extends [StoreDecl] ? [sessionId: SessionIdOf, actions: BoundActions<HandleOf<H>>] : [sessionId: SessionIdOf]) : ScopeOf<K> extends 'session-maybe' ? ([H] extends [StoreDecl] ? [sessionId: SessionIdOf | undefined, actions: BoundActions<HandleOf<H>> | undefined] : [sessionId: SessionIdOf | undefined]) : ([H] extends [StoreDecl] ? [actions: BoundActions<HandleOf<H>>] : []);
export type FactoryInjectParams<F extends keyof SlotFactoryMap & string> = FactoryDefOf<F>['scope'] extends 'session' ? ([FactoryStoreOf<F>] extends [StoreDecl] ? [sessionId: SessionIdOf, actions: BoundActions<FactoryStoreOf<F>>] : [sessionId: SessionIdOf]) : FactoryDefOf<F>['scope'] extends 'session-maybe' ? ([FactoryStoreOf<F>] extends [StoreDecl] ? [sessionId: SessionIdOf | undefined, actions: BoundActions<FactoryStoreOf<F>> | undefined] : [sessionId: SessionIdOf | undefined]) : ([FactoryStoreOf<F>] extends [StoreDecl] ? [actions: BoundActions<FactoryStoreOf<F>>] : []);
type FactoryField<F extends keyof SlotFactoryMap & string, K extends keyof SlotFactoryDef, Value> = K extends keyof SlotFactoryMap[F] ? {
    [P in K]-?: Value;
} : {
    [P in K]?: never;
};
type FactoryOutletSpec<S extends SlotScope = SlotScope> = {
    scope: S;
    inline?: true;
};
type RuntimeFactorySlots<F extends keyof SlotFactoryMap & string> = {
    [N in FactoryLocalNameOf<F>]: FactoryOutletSpec<FactoryLocalDefOf<F, N>['scope']>;
};
type FactoryInjectCollisionKeys<F extends keyof SlotFactoryMap & string> = Extract<keyof InjectFace<FactoryInjectOf<F>>, keyof (FactoryRenderPropsOf<F> & PropsStore<FactoryStoreOf<F>> & PropsLocale<FactoryLocaleOf<F>> & PropsRenderFactories & ScopeStandardProps<FactoryDefOf<F>['scope']> & {
    useFactorySlot: UseFactorySlot<F>;
})>;
type FactoryInputCollisionKeys<F extends keyof SlotFactoryMap & string> = Extract<keyof FactoryInputPropsOf<F>, keyof (FactoryRegistrationPropsOf<F> & ScopeStandardProps<FactoryDefOf<F>['scope']> & {
    useFactorySlot: UseFactorySlot<F>;
})>;
type FactoryLocalCollisionKeys<F extends keyof SlotFactoryMap & string> = {
    [N in FactoryLocalNameOf<F>]: Extract<keyof FactoryLocalInputPropsOf<F, N>, keyof (FactoryRegistrationPropsOf<F> & ScopeStandardProps<FactoryLocalDefOf<F, N>['scope']>)>;
}[FactoryLocalNameOf<F>];
type FactoryRegistrationLocalScopeCollisionKeys<F extends keyof SlotFactoryMap & string> = {
    [N in FactoryLocalNameOf<F>]: Extract<keyof FactoryRegistrationPropsOf<F>, keyof ScopeStandardProps<FactoryLocalDefOf<F, N>['scope']>>;
}[FactoryLocalNameOf<F>];
type FactoryCollisionCheck<F extends keyof SlotFactoryMap & string> = [
    FactoryInjectCollisionKeys<F> | FactoryInputCollisionKeys<F> | FactoryLocalCollisionKeys<F> | FactoryRegistrationLocalScopeCollisionKeys<F>
] extends [never] ? unknown : {
    'Factory declaration has overlapping prop ownership': FactoryInjectCollisionKeys<F> | FactoryInputCollisionKeys<F> | FactoryLocalCollisionKeys<F> | FactoryRegistrationLocalScopeCollisionKeys<F>;
};
type FactoryChildMismatchKeys<F extends keyof SlotFactoryMap & string> = {
    [K in keyof FactoryChildrenOf<F>]: K extends keyof SlotMap ? FactoryChildrenOf<F>[K] extends SlotSpec<SlotMap[K]> ? never : K : K;
}[keyof FactoryChildrenOf<F>];
type FactoryChildrenCheck<F extends keyof SlotFactoryMap & string> = [
    FactoryChildMismatchKeys<F>
] extends [never] ? unknown : {
    'Factory children must match SlotMap': FactoryChildMismatchKeys<F>;
};
export type RegisterFactoryOptions<F extends keyof SlotFactoryMap & string> = {
    name: F;
} & FactoryOutletSpec<FactoryDefOf<F>['scope']> & FactoryField<F, 'children', FactoryChildrenOf<F>> & FactoryField<F, 'store', FactoryStoreOf<F> | (() => FactoryStoreOf<F>)> & FactoryField<F, 'inject', (...args: FactoryInjectParams<F>) => FactoryInjectOf<F>> & FactoryField<F, 'locale', FactoryLocaleOf<F>> & FactoryField<F, 'slots', RuntimeFactorySlots<F>> & FactoryCollisionCheck<F> & FactoryChildrenCheck<F>;
export interface RegisterFactory {
    <F extends keyof SlotFactoryMap & string>(options: RegisterFactoryOptions<F>, component: SlotComponent<FactoryComponentPropsOf<F>>): () => void;
}
export interface StoredFactory {
    readonly name: string;
    readonly component: unknown;
    readonly scope: SlotScope;
    readonly inline?: true;
    readonly children?: Readonly<Record<string, SlotSpec<SlotEntryDef>>> | undefined;
    readonly store?: StoreDecl | undefined;
    readonly inject?: ((...args: never[]) => Record<string, unknown>) | undefined;
    readonly locale?: string | undefined;
    readonly slots?: Readonly<Record<string, FactoryOutletSpec>> | undefined;
    readonly registrant?: string | undefined;
    readonly module?: string | undefined;
}
export type SlotLabel = string | (() => string);
export type KindOptions<K extends keyof SlotMap & string, EntryKey extends EntryKeyOf<K>, M = never> = SlotMap[K]['kind'] extends 'keyed' ? {
    key: EntryKey;
    priority?: number;
} : SlotMap[K]['kind'] extends 'list' ? {
    id: string;
    order?: number;
    label?: SlotLabel;
    priority?: number;
} : SlotMap[K]['kind'] extends 'chain' ? {
    select: ChainSelect<SlotMap[K] extends {
        owner: infer O extends object;
    } ? O : object, M>;
    priority?: number;
} : SlotMap[K]['kind'] extends 'hoc' ? {
    id: string;
    key?: EntryKey;
    order?: number;
    priority?: number;
} : {
    priority?: number;
};
type RendersCheck<C, D> = [
    keyof D & keyof SlotMap & string
] extends [never] ? unknown : C extends SlotComponent<infer P> ? ('renderSlot' extends keyof P ? unknown : 'renderSlotChain' extends keyof P ? unknown : {
    'children declared but the component consumes no renderSlot': keyof D & keyof SlotMap & string;
}) : unknown;
type BaseOptions<K extends keyof SlotMap & string, EntryKey extends EntryKeyOf<K>, D extends ChildrenDecl, H, M = never, N = undefined> = {
    name: K;
    children?: D;
    store?: H;
    locale?: N;
    registrant?: string;
} & KindOptions<K, EntryKey, M>;
export interface StoredEntry {
    component: unknown;
    options: {
        key?: string;
        id?: string;
        order?: number;
        label?: SlotLabel;
        priority?: number;
    };
    select?: ((owner: never) => unknown) | undefined;
    inject?: ((...args: never[]) => Record<string, unknown>) | undefined;
    children?: Readonly<Record<string, SlotSpec<SlotEntryDef>>> | undefined;
    store?: StoreDecl | undefined;
    locale?: string | undefined;
    registrant?: string | undefined;
    module?: string | undefined;
}
export declare function resolveSlotLabel(label: SlotLabel | undefined): string | undefined;
export interface LiveSlotOccupant {
    registrant?: string;
    key?: string;
    id?: string;
    order?: number;
    priority: number;
    active: boolean;
}
export interface LiveSlotNode {
    type: 'slot';
    name: string;
    kind: SlotKind;
    scope: SlotScope;
    declaredBy?: string;
    occupants: LiveSlotOccupant[];
    children: LiveSlotNode[];
}
export interface LiveFactoryNode {
    type: 'factory';
    name: string;
    scope: SlotScope;
    registrant?: string;
    children: LiveSlotNode[];
}
export type LiveCompositionNode = LiveSlotNode | LiveFactoryNode;
export declare class SlotCore {
    private records;
    private factories;
    private mutateListeners;
    private handleScopes;
    private dirty;
    private flushScheduled;
    private abdicated;
    private entryErrorListeners;
    constructor();
    readonly registerFactory: RegisterFactory;
    factory(name: string): StoredFactory | undefined;
    factoryVersion(name: string): number;
    subscribeFactory(name: string, listener: () => void): () => void;
    isFactoryLive(definition: StoredFactory): boolean;
    register<K extends keyof SlotMap & string, const EntryKey extends EntryKeyOf<K> = EntryKeyOf<K>, const D extends ChildrenDecl = Record<never, never>, H extends StoreDecl | undefined = undefined, M = never, N extends (keyof LocaleNamespaceMap & string) | undefined = undefined, C extends SlotComponent<never> = SlotComponent<never>>(options: BaseOptions<K, EntryKey, D, H, M, N> & {
        inject?: undefined;
    }, component: C & SlotComponent<ComposedProps<K, NoInfer<EntryKey>, keyof NoInfer<D> & keyof SlotMap & string, HandleOf<NoInfer<H>>, object, NoInfer<M>, NoInfer<N>>> & RendersCheck<C, D>): () => void;
    register<K extends keyof SlotMap & string, I extends object, const EntryKey extends EntryKeyOf<K> = EntryKeyOf<K>, const D extends ChildrenDecl = Record<never, never>, H extends StoreDecl | undefined = undefined, M = never, N extends (keyof LocaleNamespaceMap & string) | undefined = undefined, C extends SlotComponent<never> = SlotComponent<never>>(options: BaseOptions<K, EntryKey, D, H, M, N> & {
        inject: (...args: InjectParams<K, H>) => I;
    }, component: C & SlotComponent<ComposedProps<K, NoInfer<EntryKey>, keyof NoInfer<D> & keyof SlotMap & string, HandleOf<NoInfer<H>>, I, NoInfer<M>, NoInfer<N>>> & RendersCheck<C, D>): () => void;
    isLive(entry: StoredEntry): boolean;
    entries(key: string): readonly StoredEntry[];
    entriesOfSlot(key: string): readonly StoredEntry[];
    spec<K extends keyof SlotMap & string>(key: K): SlotSpec<SlotMap[K]> | undefined;
    specDynamic(key: string): SlotSpec<SlotEntryDef> | undefined;
    snapshot(root?: string): LiveCompositionNode[];
    declarationEpoch(key: string): number;
    subscribe(key: string, fn: () => void): () => void;
    subscribeDeclaration(key: string, fn: () => void): () => void;
    getVersion(key: string): number;
    onMutate(fn: (key: string) => void): () => void;
    reportEntryError(key: string, entry: StoredEntry, error: unknown, info: {
        abdicate: boolean;
    }): void;
    reportFactoryError(name: string, registration: StoredEntry | StoredFactory, error: unknown): void;
    onEntryError(fn: (key: string, registration: StoredEntry | StoredFactory, error: unknown, info: {
        abdicated: boolean;
    }) => void): () => void;
    private releaseEntry;
    private releaseChildren;
    private record;
    private factoryRecord;
    private markFactoryDirty;
    private markDirty;
    private notifyDeclaration;
    private flush;
}
export declare function apply(): void;
