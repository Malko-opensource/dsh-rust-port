/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { ShortcutCommandId } from "../../../shortcuts/src/client/index.js";
import type { ComponentType } from "../../../../../../presentation-types.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { IconProps } from "../../../../../../ported/packages/client/ui-primitives/src/client/icons/props.ts";
export type SidebarRightTabPriority = 'extension' | 'builtin' | 'fallback';
export interface SidebarRightGuideEntry {
    readonly commandId?: ShortcutCommandId;
    readonly id: string;
    readonly order: number;
    readonly title: () => string;
    readonly description?: () => string;
    readonly icon?: ComponentType<IconProps>;
}
export interface SidebarRightGuideBox extends SidebarRightGuideEntry {
    readonly providerId: string;
    readonly kind: string;
}
export interface SidebarRightTabDefinition {
    readonly id: string;
    readonly kind: string;
    readonly multiple?: boolean;
    readonly keepMounted?: boolean;
    readonly patterns?: readonly string[];
    readonly priority?: SidebarRightTabPriority;
    readonly canOpen?: (address: string) => boolean;
    readonly title: (address: string) => string;
    readonly guide?: readonly SidebarRightGuideEntry[];
}
export interface SidebarRightTabClaim {
    readonly kind: string;
    readonly contentId: string;
    readonly title: string;
}
export declare class SidebarRightTabRegistry {
    private readonly ctx;
    private readonly kinds;
    private readonly ids;
    private readonly listeners;
    private registrations;
    private cached;
    private guideEntries;
    constructor(ctx: Context);
    register(definition: SidebarRightTabDefinition): () => void;
    private enter;
    private leave;
    private active;
    entries(): readonly SidebarRightTabDefinition[];
    guide(): readonly SidebarRightGuideBox[];
    get(kind: string): SidebarRightTabDefinition | undefined;
    candidates(address: string): readonly SidebarRightTabDefinition[];
    claim(address: string, kind?: string): SidebarRightTabClaim;
    subscribe(listener: () => void): () => void;
    private refresh;
}
