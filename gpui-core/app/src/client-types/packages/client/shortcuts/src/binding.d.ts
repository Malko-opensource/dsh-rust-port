import type { Branded } from "../../../util/brand/src/index.js";
export type ShortcutCommandId = Branded<'ShortcutCommandId'>;
export type ShortcutPlatform = 'macos' | 'windows' | 'linux';
export type ShortcutRuntime = 'desktop' | 'web';
export type ShortcutProfile = `${ShortcutRuntime}:${ShortcutPlatform}`;
export type ShortcutModifier = 'primary' | 'control' | 'alt' | 'shift' | 'meta';
export interface ShortcutBinding {
    readonly code: string;
    readonly secondCode?: string;
    readonly modifiers: readonly ShortcutModifier[];
}
export interface NormalizedBinding {
    readonly code: string;
    readonly secondCode?: string;
    readonly modifiers: readonly ('control' | 'alt' | 'shift' | 'meta')[];
}
export declare function normalizeBinding(binding: ShortcutBinding, platform: ShortcutPlatform): NormalizedBinding;
export declare function bindingKey(binding: NormalizedBinding): string;
export declare function presentBinding(binding: NormalizedBinding | null, platform: ShortcutPlatform): {
    keys: readonly string[];
    aria: string | undefined;
};
export declare function isWebBindingAllowed(binding: NormalizedBinding, platform: ShortcutPlatform): boolean;
