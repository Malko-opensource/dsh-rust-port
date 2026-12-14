/// <reference types="react" preserve="true" />
import type {} from "../../../../../../gateway/declarations/vendor/cordis/src/events.js";
/// <reference types="react" preserve="true" />
import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { ContextMenus, ContextMenuTarget, MenuPoint } from "../../../../../../client-modules/packages/client/ui-context-menu/src/client/types.js";
export {};
export interface ContextMenuButtonInjected {
    hooks: {
        /** Instance id of the element that opened the current popup; null when opened without one and after dismissal. */
        opener: ObservableSnapshot<string | null>;
        registeredKinds: ContextMenus['registeredKinds'];
    };
    /**
     * Close the popup this button opened, or open a new one for its target.
     * @param button - instance id of the activated button.
     * @param target - captured object.
     * @param point - viewport anchor below the button.
     */
    toggle: (button: string, target: ContextMenuTarget, point: MenuPoint) => void;
}
export {};
