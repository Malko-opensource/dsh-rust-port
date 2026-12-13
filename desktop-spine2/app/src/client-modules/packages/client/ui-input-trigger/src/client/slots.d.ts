import type {} from "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import type { InputTriggerCrumb, PickAction } from "../types.js";
import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { MenuState } from "../core/contract.js";
export interface MenuViewInjected {
    menu: SnapshotStore<MenuState>;
    headers: SnapshotStore<ReadonlyMap<string, readonly InputTriggerCrumb[]>>;
    onPick: (source: string, index: number, action?: PickAction) => void;
    onHover: (source: string, index: number) => void;
    onCrumb: (source: string, index: number) => void;
    onDismiss: () => void;
}
