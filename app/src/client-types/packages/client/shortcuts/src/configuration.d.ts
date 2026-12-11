import type { NormalizedBinding, ShortcutBinding, ShortcutCommandId, ShortcutPlatform, ShortcutProfile, ShortcutRuntime } from "./binding.js";
export interface ShortcutDocument {
    readonly schemaVersion: 1 | 2;
    readonly profiles: Readonly<Partial<Record<ShortcutProfile, Readonly<Record<string, ShortcutBinding | null>>>>>;
}
export interface ShortcutDefinition {
    readonly id: ShortcutCommandId;
    readonly defaults: Readonly<Partial<Record<ShortcutProfile, ShortcutBinding>>>;
    readonly fixed?: readonly [ShortcutBinding, ...ShortcutBinding[]];
}
export type BindingIssue = 'reserved' | 'unsupported-browser' | 'modifier-required' | 'unsupported-key';
export interface EffectiveShortcut {
    readonly id: ShortcutCommandId;
    readonly binding: NormalizedBinding | null;
    readonly modified: boolean;
    readonly conflicts: readonly ShortcutCommandId[];
    readonly issue: BindingIssue | null;
}
export type ShortcutEdit = {
    type: 'set';
    id: ShortcutCommandId;
    binding: ShortcutBinding | null;
} | {
    type: 'reset';
    id: ShortcutCommandId;
} | {
    type: 'reset-all';
};
export declare function parseBinding(value: unknown): ShortcutBinding | null;
export declare function parseShortcutDocument(raw: string | null): ShortcutDocument | 'invalid' | 'future';
export declare function bindingIssue(binding: NormalizedBinding, runtime: ShortcutRuntime, platform: ShortcutPlatform): BindingIssue | null;
export declare function resolveShortcutDefault(definition: ShortcutDefinition, runtime: ShortcutRuntime, platform: ShortcutPlatform): ShortcutBinding | undefined;
export declare function effectiveShortcuts(definitions: readonly ShortcutDefinition[], document: ShortcutDocument, runtime: ShortcutRuntime, platform: ShortcutPlatform): readonly EffectiveShortcut[];
export declare function overlappingBindings(left: NormalizedBinding, right: NormalizedBinding): boolean;
export declare function editShortcutDocument(document: ShortcutDocument, edit: ShortcutEdit, runtime: ShortcutRuntime, platform: ShortcutPlatform): ShortcutDocument;
export declare function parseShortcutEdit(value: unknown): ShortcutEdit;
export declare function parseShortcutDefinitions(value: unknown): readonly ShortcutDefinition[];
