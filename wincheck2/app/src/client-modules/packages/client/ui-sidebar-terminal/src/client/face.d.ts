/// <reference types="react" preserve="true" />
import type { WebTerminalId } from "../../../../../../gateway/declarations/packages/api/terminal-controller/src/types.js";
import type { TerminalView, TerminalViewState } from "../../../../../../client-types/packages/api/terminal-controller/src/client/index.js";
import type { HostObservable } from "../../../ui-slots/src/client/renderer.js";
export interface TerminalInjected {
    readonly view: (key: string) => TerminalView;
    readonly keyedHooks: {
        readonly terminal: (key: string) => HostObservable<TerminalViewState>;
    };
}
declare module "../../../../../../client-types/packages/client/ui-sidebar-right/src/client/index.js" {
    interface SidebarRightTabParamsMap {
        terminal: {
            terminalId: WebTerminalId;
        } | {
            shellPath: string;
        };
    }
}
