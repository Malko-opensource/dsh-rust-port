import type { AccountClientMetadata, AccountView } from "../../../../../../gateway/declarations/packages/account/deepseek-account/src/types.js";
export interface AccountUiState {
    readonly view: AccountView | undefined;
    readonly failed: boolean;
}
export interface AccountUi {
    getSnapshot(): AccountUiState;
    clientMetadata(locale: string): AccountClientMetadata;
}
export interface AccountNotificationsOwnerProps {
    active: boolean;
    openAccount: () => void;
}
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        accountUi: AccountUi;
    }
    interface Events {
        'account-ui/change'(state: AccountUiState, reset: boolean): void;
        'account-ui/refresh'(): Promise<void>;
    }
}
declare module "../../../ui-slots/src/client/index.js" {
    interface SlotMap {
        'settings.launcher.notifications': {
            kind: 'single';
            scope: 'root';
            owner: AccountNotificationsOwnerProps;
        };
    }
}
