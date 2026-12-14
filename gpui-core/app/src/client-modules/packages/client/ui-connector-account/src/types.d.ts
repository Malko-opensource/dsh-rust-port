import type { Branded } from "../../../../../client-types/packages/util/brand/src/index.js";
import type { LocalizedText } from "../../../../../client-types/packages/util/package-manifest/src/index.js";
export type ConnectorOperationId = Branded<'ConnectorOperationId'>;
export interface ConnectorOperation<Kind extends string, Phase extends string> {
    readonly id: ConnectorOperationId;
    readonly kind: Kind;
    readonly phase: Phase;
    readonly cancellable: boolean;
    readonly authorizationUrl?: string;
}
export interface ConnectorOperationResult<Kind extends string, Failure = unknown> {
    readonly id: ConnectorOperationId;
    readonly kind: Kind;
    readonly outcome: 'succeeded' | 'cancelled' | 'failed';
    readonly failure?: Failure;
}
export interface ConnectorAccountView<Account, Kind extends string, Phase extends string, Failure = unknown> {
    readonly account: Account;
    readonly operation?: ConnectorOperation<Kind, Phase>;
    readonly result?: ConnectorOperationResult<Kind, Failure>;
}
export type AnyConnectorAccountView = ConnectorAccountView<unknown, string, string>;
export type ConnectorOperationKindOf<View extends AnyConnectorAccountView> = NonNullable<View['result']>['kind'];
export type ConnectorAccountPhase = 'checking' | 'connecting' | 'connected' | 'disconnected' | 'unavailable';
export type ConnectorAccountCommand = {
    readonly kind: 'start';
    readonly operation: string;
} | {
    readonly kind: 'cancel';
} | {
    readonly kind: 'open';
};
export interface ConnectorAccountConfirmation {
    readonly title: LocalizedText;
    readonly body: LocalizedText;
    readonly label: LocalizedText;
}
export interface ConnectorAccountButton {
    readonly label: LocalizedText;
    readonly command: ConnectorAccountCommand;
    readonly variant?: 'primary' | 'ghost';
    readonly confirm?: ConnectorAccountConfirmation;
}
export interface ConnectorAccountNote {
    readonly text: LocalizedText;
    readonly button?: ConnectorAccountButton;
}
export interface ConnectorAccountFailure {
    readonly text: LocalizedText;
    readonly details?: readonly string[];
}
export interface ConnectorAccountDisplay {
    readonly phase: ConnectorAccountPhase;
    readonly status: LocalizedText;
    readonly badge?: LocalizedText;
    readonly buttons: readonly ConnectorAccountButton[];
    readonly connect?: Extract<ConnectorAccountCommand, {
        readonly kind: 'start';
    }>;
    readonly detail?: LocalizedText;
    readonly notes: readonly ConnectorAccountNote[];
    readonly failure?: ConnectorAccountFailure;
}
export interface ConnectorAccountCopy {
    readonly title: LocalizedText;
    readonly hint: LocalizedText;
    readonly activation: {
        readonly title: LocalizedText;
        readonly body: LocalizedText;
        readonly connect: LocalizedText;
    };
}
export interface ConnectorAccountEntry {
    readonly key: string;
    readonly packageName?: string;
    readonly copy: ConnectorAccountCopy;
    readonly display: ConnectorAccountDisplay;
    readonly operation?: {
        readonly id: ConnectorOperationId;
        readonly authorizationUrl?: string;
    };
    readonly result?: {
        readonly id: ConnectorOperationId;
        readonly notice?: LocalizedText;
    };
}
export interface ConnectorAccountsView {
    readonly accounts: readonly ConnectorAccountEntry[];
}
export interface ConnectorAccountSource<View extends AnyConnectorAccountView> {
    snapshot(): View;
    observe(listener: () => void): () => void;
    refresh(): void;
    start(kind: ConnectorOperationKindOf<View>): ConnectorOperationId | Promise<ConnectorOperationId>;
    cancel(id: ConnectorOperationId): Promise<void>;
}
export interface ConnectorAccountOperation<Kind extends string> {
    readonly kind: Kind;
    readonly notice?: LocalizedText;
}
export interface ConnectorAccountRegistration<View extends AnyConnectorAccountView> {
    readonly key: string;
    readonly packageName?: string;
    readonly source: ConnectorAccountSource<View>;
    readonly operations: readonly ConnectorAccountOperation<ConnectorOperationKindOf<View>>[];
    readonly copy: ConnectorAccountCopy;
    readonly present: (view: View) => ConnectorAccountDisplay;
}
