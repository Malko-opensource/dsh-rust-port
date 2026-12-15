import type { RemoteResult } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { WebTerminalId, WebTerminalInfo } from "../../../../../../gateway/declarations/packages/api/terminal-controller/src/types.js";
type Inventory = ReadonlyMap<WebTerminalId, WebTerminalInfo>;
export declare class TerminalInventory {
    private readonly load;
    private state;
    private items;
    private readonly pending;
    constructor(load: () => Promise<RemoteResult<WebTerminalInfo[]>>);
    read(refresh?: boolean): Promise<Inventory>;
    private loadRequest;
    update(info: WebTerminalInfo): void;
    remove(id: WebTerminalId): void;
    reconcile(terminals: readonly WebTerminalInfo[]): void;
    reset(): Promise<Inventory> | undefined;
    dispose(): Promise<void>;
}
export {};
