/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-modules/packages/client/resources/src/client/contract.js";
import type {} from "../../../ui-renderer/src/client/index.js";
import type {} from "../../../ui-context-menu/src/client/index.js";
import type {} from "../../../shortcuts/src/client/index.js";
export {};
import type {} from "../../../ui-renderer/src/client/index.js";
import type {} from "../../../ui-session/src/client/index.js";
import type {} from "../../../ui-layout/src/client/index.js";
import type {} from "../../../ui-conversation/src/client/index.js";
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import { type SidebarRightController } from "./service.js";
import { SidebarRightTabRegistry } from "./tab-registry.js";
export type { SidebarRightTarget } from "../../../../../../client-modules/packages/client/ui-sidebar-right/src/client/focus.js";
export type { RightbarSeatProps, SidebarRightInjected, SidebarRightPresentation } from "../../../../../../client-type-fragments/packages/client/ui-sidebar-right/src/client/shell/SidebarRight.js";
export type { GuideBodyProps, GuideInjected } from "../../../../../../client-type-fragments/packages/client/ui-sidebar-right/src/client/tabs/guide/GuideBody.js";
export type { ExpandButtonProps } from "../../../../../../client-type-fragments/packages/client/ui-sidebar-right/src/client/shell/ExpandButton.js";
export type { SidebarRightState, SurfaceState } from "./stores.js";
export type { ISidebarRight, SidebarRightOpenContentOptions, SidebarRightOpenResourceOptions, SidebarRightOpenTabOptions, SidebarRightPlacement, SidebarRightCloseHandler, SurfaceActions, } from "./service.js";
export type { SidebarRightGuideBox, SidebarRightGuideEntry, SidebarRightTabClaim, SidebarRightTabDefinition, SidebarRightTabPriority, } from "./tab-registry.js";
export type { SidebarRightTabInfo, SidebarRightTabInjected, UseSidebarRightTabInfo, SidebarRightTabActions, SidebarRightTabMenuOwnerProps, SidebarRightTabNavigation, SidebarRightTabPlacement, SidebarRightGuideEntryOwnerProps, SidebarRightGuideActionEntry, SidebarRightGuideActionsOwnerProps, } from "../../../../../../client-modules/packages/client/ui-sidebar-right/src/client/contract/slots.js";
export type { SidebarRightNavigationParams, SidebarRightResourceParams, SidebarRightResourceParamsMap, SidebarRightTabParams, SidebarRightTabParamsFor, SidebarRightTabParamsMap, } from "../../../../../../ported/packages/client/ui-sidebar-right/src/client/contract/params.ts";
export type { FloatRect, PaneId, TabId, TabRecord } from "../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
export type { PinResource, SidebarRightNavigator, TabOccurrence, SidebarRightOccurrenceId } from "./tab-domain.js";
export type { SidebarRightKey } from "../../../../../../ported/packages/client/ui-sidebar-right/src/client/locales.ts";
export type { OpenContentIntent } from "./stores.js";
export type { SidebarRightOpenTab } from "./tab-inventory.js";
export declare const inject: string[];
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        sidebarRight: SidebarRightController;
        sidebarRightTabs: SidebarRightTabRegistry;
    }
}
export declare function apply(ctx: ClientContext): void;
