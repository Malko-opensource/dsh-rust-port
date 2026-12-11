import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { ClientRemote } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { ConnectorOperationId } from "../../../../../../gateway/declarations/packages/client/ui-connector-account/src/types.js";
import type { ConnectorAccountsState } from "./types.js";
export declare function openAuthorizationPage(url: string | undefined): void;
export declare class BrowserAccounts {
    private readonly ctx;
    readonly state: SnapshotStore<ConnectorAccountsState>;
    private readonly followed;
    private seq;
    private disposed;
    private readonly stream;
    private readonly observing;
    constructor(ctx: Context, remote: Pick<ClientRemote['connectorAccounts'], 'watch'>);
    follow(key: string, id: ConnectorOperationId): void;
    failed(): void;
    dismissNotice(): void;
    dispose(): Promise<void>;
    private observe;
    private show;
    private track;
    private notify;
    private patch;
}
