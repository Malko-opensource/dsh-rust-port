import type { ActionsDecl, ObservableSnapshot, StoreHandle, StoreInstance, StoreSpec } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
export type { ActionsDecl, BakedActions, BoundActions, DefineStore, HandleOf, MaybeSnapshotSelectorHook, ObservableSnapshot, PropsStore, SnapshotSelectorHook, StoreDecl, StoreFactory, StoreHandle, StoreInstance, StoreSpec, } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
export interface SnapshotStore<T> extends ObservableSnapshot<T> {
    update(mutator: (draft: T) => void): void;
    set(next: T): void;
}
export declare function notifySubscribers<Args extends readonly unknown[]>(listeners: Iterable<(...args: Args) => void>, label: string, ...args: Args): void;
export declare function shallowEqual(a: unknown, b: unknown): boolean;
export declare function createSnapshotStore<T>(init: T, opts?: {
    flush?: 'raf' | 'sync';
    persist?: {
        name: string;
    };
}): SnapshotStore<T>;
export interface EngineStoreInstance<T, A extends ActionsDecl<T>> extends StoreInstance<T, A> {
    readonly store: SnapshotStore<T>;
}
export interface EngineStoreHandle<T, A extends ActionsDecl<T>> extends StoreHandle<T, A> {
    create(scopeKey?: string): EngineStoreInstance<T, A>;
}
export declare function defineStore<T, A extends ActionsDecl<T>>(decl: StoreSpec<T, A> & {
    actions: A & ActionsDecl<T>;
}): EngineStoreHandle<T, A>;
