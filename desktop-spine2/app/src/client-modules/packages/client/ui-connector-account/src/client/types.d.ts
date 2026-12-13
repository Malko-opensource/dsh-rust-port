import type { ClientRemote } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { HostObservable } from "../../../ui-slots/src/client/index.js";
import type { LocalizedText } from "../../../../../../gateway/declarations/packages/util/package-manifest/src/index.js";
import type { ConnectorAccountEntry, ConnectorOperationId } from "../../../../../../gateway/declarations/packages/client/ui-connector-account/src/types.js";
export type ConnectorAccountNotice = {
    readonly seq: number;
    readonly kind: 'succeeded';
    readonly text: LocalizedText;
} | {
    readonly seq: number;
    readonly kind: 'action-failed';
};
export interface ConnectorAccountsState {
    readonly accounts: ReadonlyMap<string, ConnectorAccountEntry>;
    readonly linked: boolean;
    readonly notice: ConnectorAccountNotice | undefined;
}
export interface ConnectorAccountFace {
    hooks: {
        connectorAccounts: HostObservable<ConnectorAccountsState>;
    };
    readonly start: ClientRemote['connectorAccounts']['start'];
    readonly cancel: ClientRemote['connectorAccounts']['cancel'];
    readonly resolveText: (text: LocalizedText) => string;
    readonly follow: (key: string, id: ConnectorOperationId) => void;
    readonly failed: () => void;
    readonly dismissNotice: () => void;
}
export interface ConnectorBundleAccountFace extends ConnectorAccountFace {
    readonly account: string;
}
export interface ConnectorAccountFactoryInput {
    readonly account: string;
    readonly presentation: 'section' | 'status';
}
declare module "../../../ui-slots/src/client/index.js" {
    interface SlotFactoryMap {
        'connector.account': {
            scope: 'root';
            props: ConnectorAccountFactoryInput;
            locale: 'connectorAccount';
            inject: ConnectorAccountFace;
        };
    }
}
