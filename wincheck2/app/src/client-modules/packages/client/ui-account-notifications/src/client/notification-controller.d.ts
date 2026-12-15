import type { AccountNotification, AccountNotificationBatch, AccountNotificationEvent, AccountNotificationId } from "../../../../../../gateway/declarations/packages/account/deepseek-account/src/types.js";
export type AccountNotice = AccountNotification;
export interface NotificationControllerOptions {
    readonly pollIntervalMs: () => number;
    readonly locale: string;
    read: (locale: string) => Promise<AccountNotificationBatch | null>;
    readContent: (id: AccountNotificationId, locale: string) => Promise<AccountNotification | null>;
    reportEvent: (id: AccountNotificationId, event: AccountNotificationEvent) => Promise<boolean>;
    publish: (notices: readonly AccountNotice[]) => void;
}
export interface NotificationController {
    begin(): void;
    end(): void;
    refresh(): Promise<void>;
    setLocale(locale: string): Promise<void>;
    shown(id: AccountNotificationId): void;
    ctaClicked(id: AccountNotificationId): void;
    dismiss(id: AccountNotificationId): void;
}
export declare function createNotificationController(options: NotificationControllerOptions): NotificationController;
