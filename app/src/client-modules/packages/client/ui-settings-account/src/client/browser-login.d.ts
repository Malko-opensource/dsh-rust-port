import type { AccountView } from "../../../../../../gateway/declarations/packages/account/deepseek-account/src/types.js";
export declare class BrowserLogin {
    private readonly destination;
    private popup;
    private navigated;
    private attempt;
    constructor(destination: (authorizeUrl: string) => string);
    start(request: () => Promise<AccountView>, latest: () => AccountView | undefined): Promise<void>;
    begin(): void;
    follow(view: AccountView): void;
    update(view: AccountView | undefined): void;
    dispose(): void;
}
