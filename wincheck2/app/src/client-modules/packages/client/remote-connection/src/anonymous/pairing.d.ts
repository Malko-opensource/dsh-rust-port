import type { PairingLocaleKey } from "../../../../../../ported/packages/client/remote-connection/src/anonymous/locales.ts";
export interface PairingBrowser {
    request: typeof fetch;
    navigate: (url: string) => void;
}
export interface PairingRecovery {
    readonly requestTtlMs: number;
    readonly pollIntervalMs: number;
    readonly requestTimeoutMs: number;
    readonly maxRetries: number;
    readonly retryMaxDelayMs: number;
}
type Styles = Readonly<Record<string, string | undefined>>;
export declare function mountPairing(method: HTMLElement, styles: Styles, t: Readonly<Record<PairingLocaleKey, string>>, requestLabel: string, browser: PairingBrowser, recovery: PairingRecovery): () => void;
export {};
