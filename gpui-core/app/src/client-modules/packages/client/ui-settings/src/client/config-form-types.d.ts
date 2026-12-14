import type { SettingsPathOpView } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
export interface ConfigFormSnapshot<T> {
    status: 'loading' | 'ready' | 'unavailable';
    value: T | undefined;
    base: unknown;
    user: unknown;
    revision: number | undefined;
    writable: boolean;
}
export interface ConfigForm<T> {
    getSnapshot(): ConfigFormSnapshot<T>;
    subscribe(listener: () => void): () => void;
    mutate(ops: readonly SettingsPathOpView[], expectedRevision?: number): Promise<boolean>;
    set(field: string, value: unknown): Promise<boolean>;
    unset(field: string): Promise<boolean>;
}
