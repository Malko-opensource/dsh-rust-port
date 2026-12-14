import type { BoundActions, HostObservable } from "../../../ui-slots/src/client/index.js";
import type { Branded } from "../../../../../../client-types/packages/util/brand/src/index.js";
import type { createLayoutStore } from "./stores.js";
export type MainPanelId = Branded<'MainPanelId'>;
export interface PanelInfo {
    readonly activePanelId: MainPanelId | null;
}
export type PanelActions = BoundActions<ReturnType<typeof createLayoutStore>>;
export interface ILayout {
    readonly panelInfo: HostObservable<PanelInfo>;
    selectPanel(panelId: MainPanelId | null): void;
    beginNavigation(): AbortSignal;
    toggleSidebar(): void;
    openRightbar(track: boolean, fullscreen: boolean): void;
    closeRightbar(): void;
}
export declare class LayoutController implements ILayout {
    private readonly panels;
    private readonly hasMainPanel;
    readonly panelInfo: HostObservable<PanelInfo>;
    private navigation;
    constructor(panels: PanelActions, hasMainPanel: (id: MainPanelId) => boolean, panelInfo: HostObservable<PanelInfo>);
    selectPanel(panelId: MainPanelId | null): void;
    beginNavigation(): AbortSignal;
    dispose(): void;
    toggleSidebar(): void;
    openRightbar(track: boolean, fullscreen: boolean): void;
    closeRightbar(): void;
}
