import type { mountPairing, PairingRecovery } from "./pairing.js";
import type { pairingLocales, pairingMethodLabels } from "../../../../../../ported/packages/client/remote-connection/src/anonymous/locales.ts";
interface PairingElement extends HTMLElement {
    connectedCallback(): void;
    disconnectedCallback(): void;
}
export declare function definePairingElement(mount: typeof mountPairing, locales: typeof pairingLocales, labels: typeof pairingMethodLabels, css: string, recovery: PairingRecovery): new () => PairingElement;
export {};
