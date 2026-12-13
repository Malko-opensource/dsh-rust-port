import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { FC } from "../../../../../../presentation-types.js";
import type { DocumentPortalProps } from "./document-portal.js";
import type { DocumentViewport } from "./document-viewport.js";
import { SlotRegistry } from "./registry.js";
export { SlotRegistry } from "./registry.js";
export type { RootOwnerProps } from "./registry.js";
export type { ChainRenderOpts, HostObservable, RenderOpts, SnapshotSelectorHook, SlotRenderer, ScopedStandardSourceBinding, SlotRendererHost, SlotScopeAdapter, StandardSourceBinding, StoreInstanceLike, } from "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
export interface UiRendererService {
    mount: (container: HTMLElement) => () => void;
}
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface GlobalStandardProps {
        useDocumentPortal: () => FC<DocumentPortalProps>;
        useDocumentViewport: () => DocumentViewport;
    }
}
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Events {
        'slots/changed'(key: string): void;
    }
    interface Context {
        slots: SlotRegistry;
        uiRenderer: UiRendererService;
    }
}
export declare const inject: string[];
export declare function apply(ctx: Context): void;
