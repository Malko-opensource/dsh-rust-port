/// <reference types="react" preserve="true" />
import type {} from "../../../../../../gateway/declarations/vendor/cordis/src/events.js";
import type {} from "../../../locale/src/client/index.js";
import type {} from "../../../ui-renderer/src/client/index.js";
import type {} from "../../../ui-session/src/client/index.js";
import type {} from "../../../ui-theme/src/client/index.js";
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { SnapshotSelectorHook } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { PanelInfo } from "../../../../../../client-modules/packages/client/ui-layout/src/client/service.js";
import { zh } from "../../../../../../ported/packages/client/ui-layout/src/client/shortcut-locales.ts";
export { LayoutController } from "../../../../../../client-modules/packages/client/ui-layout/src/client/service.js";
export type { ILayout, MainPanelId, PanelInfo } from "../../../../../../client-modules/packages/client/ui-layout/src/client/service.js";
export type UsePanelInfo = SnapshotSelectorHook<PanelInfo>;
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        layout: import("../../../../../../client-modules/packages/client/ui-layout/src/client/service.js").ILayout;
    }
}
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        'shortcuts.layout': keyof typeof zh;
    }
    interface GlobalStandardProps {
        usePanelInfo: UsePanelInfo;
    }
    interface SlotMap {
        'sidebar': {
            kind: 'single';
            scope: 'root';
            owner: SidebarOwnerProps;
        };
        'main': {
            kind: 'keyed';
            scope: 'root';
        };
        'rightbar': {
            kind: 'single';
            scope: 'root';
            owner: RightbarOwnerProps;
        };
        'shell.bottom': {
            kind: 'single';
            scope: 'root';
        };
        'shell.overlay': {
            kind: 'list';
            scope: 'root';
        };
        'shell.leading': {
            kind: 'single';
            scope: 'root';
        };
    }
}
export interface SidebarOwnerProps {
    collapsed: boolean;
    width: number;
    drawer: boolean;
    animating: boolean;
}
export interface RightbarOwnerProps {
    width: number;
    viewportWidth: number;
    canShow: boolean;
}
export declare const inject: string[];
export declare function apply(ctx: ClientContext): void;
