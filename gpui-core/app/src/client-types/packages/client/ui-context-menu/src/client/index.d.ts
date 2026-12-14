import type {} from "../../../ui-renderer/src/client/index.js";
import type {} from "../../../ui-layout/src/client/index.js";
import type {} from "../../../locale/src/client/index.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { SyncedConfig } from "../../../../../../gateway/declarations/packages/client/config/src/types.js";
import type { ContextMenuConfig } from "../types.js";
import type { ContextMenuButtonInjected } from "../../../../../../client-type-fragments/packages/client/ui-context-menu/src/client/Button.js";
import type { ContextMenuButtonProps } from "../../../../../../client-modules/packages/client/ui-context-menu/src/client/types.js";
import type { ContextMenus, ContextMenuTarget, ContextMenuIcon, UseContextMenu } from "../../../../../../client-modules/packages/client/ui-context-menu/src/client/types.js";
export type { ContextMenus, ContextMenuTarget, ContextMenuTargetMap, MenuPoint, MenuAction, MenuActionView, MenuContribution, MenuResolution } from "../../../../../../client-modules/packages/client/ui-context-menu/src/client/types.js";
export type { ContextMenuBindings, ContextMenuTriggerProps, UseContextMenu } from "../../../../../../client-modules/packages/client/ui-context-menu/src/client/types.js";
export type { ContextMenuIcon, ContextMenuButtonProps } from "../../../../../../client-modules/packages/client/ui-context-menu/src/client/types.js";
export { createMenuStore } from "../../../../../../client-modules/packages/client/ui-context-menu/src/client/store.js";
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        contextMenus: ContextMenus;
    }
}
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface GlobalStandardProps {
        useContextMenu: UseContextMenu;
    }
    interface SlotFactoryMap {
        'contextMenu.button': {
            scope: 'root';
            props: ContextMenuButtonProps;
            inject: ContextMenuButtonInjected;
        };
    }
    interface SlotMap {
        'contextMenu.icon': {
            kind: 'keyed';
            scope: 'root';
            inline: true;
            owner: {
                icon: ContextMenuIcon;
            };
        };
        'contextMenu.content': {
            kind: 'keyed';
            scope: 'root';
            owner: {
                target: ContextMenuTarget;
                dismiss: () => void;
            };
        };
    }
    interface LocaleNamespaceMap {
        contextMenu: 'failed' | 'back';
    }
}
export declare const inject: string[];
export declare function apply(ctx: Context, config: SyncedConfig<ContextMenuConfig>): void;
