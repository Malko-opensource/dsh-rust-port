type NativeSlotContent = import("svelte").Snippet | string | number | bigint | boolean | null | undefined | Iterable<NativeSlotContent> | PromiseLike<NativeSlotContent>;
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";

import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { SessionAreaProps, SlotEntryDef, SlotScope, SlotSpec, StoredEntry, StoredFactory, Translate } from "./index.js";
export interface LocaleFace extends HostObservable<{
    revision: number;
}> {
    bind(ns: string): Translate;
}
export type HostObservable<T> = ObservableSnapshot<T>;
export declare function standardHookPropName(name: string): string;
export interface StoreInstanceLike {
    getSnapshot(): unknown;
    subscribe(fn: () => void): () => void;
    readonly actions: Record<string, (...params: never[]) => void>;
}
export type KeyedStandardSource = (key: string, member?: string) => HostObservable<unknown> | undefined;
export interface StandardSourceBinding {
    readonly key: string | undefined;
    readonly hooks: Readonly<Record<string, HostObservable<unknown> | undefined>>;
    readonly keyedHooks: Readonly<Record<string, KeyedStandardSource | undefined>>;
    readonly props: Readonly<Record<string, unknown>>;
}
export interface ScopedStandardSourceBinding extends StandardSourceBinding {
    readonly key: string;
    readonly ctx: Context;
}
export interface SlotScopeAdapter {
    readonly current: HostObservable<StandardSourceBinding>;
    bindingSource(target: SessionAreaProps['session']): HostObservable<StandardSourceBinding>;
    renderArea?(binding: StandardSourceBinding, props: SessionAreaProps): NativeSlotContent;
}
export interface RootStandardSourceContribution {
    readonly hooks?: Readonly<Record<string, HostObservable<unknown>>>;
    readonly keyedHooks?: Readonly<Record<string, KeyedStandardSource>>;
    readonly props?: Readonly<Record<string, unknown>>;
}
export interface RenderOpts {
    entryKey?: string;
    only?: string;
    fallback?: NativeSlotContent;
    hookContext?: unknown;
}
export interface SlotRendererHost {
    subscribe(key: string, fn: () => void): () => void;
    getVersion(key: string): number;
    entriesOf(key: string): readonly StoredEntry[];
    entriesOfSlot(key: string): readonly StoredEntry[];
    reportEntryError(key: string, entry: StoredEntry, error: unknown, info: {
        abdicate: boolean;
    }): void;
    reportFactoryError(name: string, registration: StoredEntry | StoredFactory, error: unknown): void;
    specOf(key: string): SlotSpec<SlotEntryDef> | undefined;
    isLive(entry: StoredEntry): boolean;
    storeOf(entry: StoredEntry, scopeBinding: ScopedStandardSourceBinding | undefined): StoreInstanceLike | undefined;
    factoryStoreOf(definition: StoredFactory, scopeBinding: ScopedStandardSourceBinding | undefined, occurrence: object): StoreInstanceLike | undefined;
    retainFactoryOccurrence(definition: StoredFactory, occurrence: object): () => void;
    subscribeFactory(name: string, fn: () => void): () => void;
    getFactoryVersion(name: string): number;
    factoryOf(name: string): StoredFactory | undefined;
    isFactoryLive(definition: StoredFactory): boolean;
    readonly root: HostObservable<StandardSourceBinding>;
    readonly scopeRevision: HostObservable<number>;
    scope(scope: Exclude<SlotScope, 'root'>): SlotScopeAdapter | undefined;
    locale?: LocaleFace | undefined;
}
export interface SlotRenderer {
    renderRoot(host: SlotRendererHost, ownerProps: object): { component: import("svelte").Component<never>; props: object };
}
export declare class StaleAuthorizationError extends Error {
}
export declare class SlotOwnershipError extends Error {
}
