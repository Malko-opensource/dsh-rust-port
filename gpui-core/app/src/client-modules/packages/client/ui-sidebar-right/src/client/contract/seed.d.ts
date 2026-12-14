/// <reference types="react" preserve="true" />
import type { TabRecord } from "../../../../ui-dockkit/src/client/contract/types.js";
import type { SidebarRightTabRegistry } from "../../../../../../../client-types/packages/client/ui-sidebar-right/src/client/tab-registry.js";
export interface SidebarRightSeed {
    readonly kind: string;
    readonly title: string;
}
export declare function defaultSeed(tabs: SidebarRightTabRegistry): SidebarRightSeed;
export declare const GUIDE_KIND = "guide";
export declare function pageAddress(kind: string): string;
export declare function contentPrefix(kind: string): string;
export declare function isContentTab(tab: TabRecord): boolean;
