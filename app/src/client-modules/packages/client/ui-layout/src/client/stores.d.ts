import { type EngineStoreHandle } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { MainPanelId } from "./service.js";
type LayoutState = {
    panelInfo: {
        activePanelId: MainPanelId | null;
    };
    layoutInfo: LayoutInfo;
};
type LayoutInfo = {
    sidebar: number;
    viewportWidth: number;
    narrowExpanded: boolean;
    rightbar: number | null;
    rightbarShown: boolean;
    rightbarTrack: boolean;
    rightbarFullscreen: boolean;
    rightbarInstant: boolean;
};
type LayoutActions = {
    selectPanel: (draft: LayoutState, panelId: MainPanelId | null) => void;
    retainMainPanels: (draft: LayoutState, panelIds: readonly string[]) => void;
    setSidebar: (draft: LayoutState, px: number) => void;
    toggleSidebar: (draft: LayoutState) => void;
    setViewportWidth: (draft: LayoutState, width: number) => void;
    setRightbar: (draft: LayoutState, px: number) => void;
    openRightbar: (draft: LayoutState, track: boolean, fullscreen: boolean) => void;
    closeRightbar: (draft: LayoutState) => void;
};
export declare function createLayoutStore(): EngineStoreHandle<LayoutState, LayoutActions>;
export {};
