import type { Branded } from "../../../util/brand/src/index.js";
import type { BindingIssue, ShortcutDefinition, ShortcutDocument, ShortcutEdit } from "./configuration.js";
import type { ShortcutCommandId, ShortcutPlatform, ShortcutRuntime } from "./binding.js";
export type ShortcutRevision = Branded<'ShortcutRevision'>;
export interface ShortcutConfigSnapshot {
    readonly revision: ShortcutRevision;
    readonly sequence: number;
    readonly document: ShortcutDocument;
    readonly status: 'loading' | 'ready' | 'unreadable';
    readonly error: 'read' | 'invalid' | 'future' | null;
    readonly usingDefaults: boolean;
}
export interface ShortcutSaveResult {
    readonly status: 'saved' | 'stale' | 'unreadable' | 'write-failed' | 'not-ready' | 'conflict';
    readonly snapshot: ShortcutConfigSnapshot;
    readonly issue?: BindingIssue;
    readonly conflicts?: readonly ShortcutCommandId[];
}
export interface ShortcutStorage {
    read(): string | null | Promise<string | null>;
    write(raw: string): void | Promise<void>;
}
export interface DesktopShortcutsApi {
    get(definitions: readonly ShortcutDefinition[]): Promise<ShortcutConfigSnapshot>;
    edit(edit: ShortcutEdit, revision: ShortcutRevision): Promise<ShortcutSaveResult>;
    subscribe(listener: (snapshot: ShortcutConfigSnapshot) => void): () => void;
    recording(active: boolean): Promise<void>;
}
export declare function initialShortcutConfig(): ShortcutConfigSnapshot;
export declare class ShortcutPersistence {
    private readonly storage;
    private readonly runtime;
    private readonly platform;
    private readonly rereadBeforeWrite;
    private readonly publish;
    private snapshot;
    private raw;
    private queue;
    private definitions;
    private active;
    constructor(storage: ShortcutStorage, runtime: ShortcutRuntime, platform: ShortcutPlatform, rereadBeforeWrite: boolean, publish: (snapshot: ShortcutConfigSnapshot) => void);
    setDefinitions(definitions: readonly ShortcutDefinition[] | null): void;
    dispose(): void;
    readCurrent(): Promise<ShortcutConfigSnapshot>;
    edit(edit: ShortcutEdit, revision: ShortcutRevision): Promise<ShortcutSaveResult>;
    private serialize;
    private accept;
    private read;
}
