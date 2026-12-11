import { definePairingElement } from "./element.js";
import { mountPairing } from "./pairing.js";
import { pairingLocales, pairingMethodLabels } from "../../../../../../ported/packages/client/remote-connection/src/anonymous/locales.ts";
import { pairingStyles } from "../../../../../../ported/packages/client/remote-connection/src/anonymous/styles.ts";
export function renderPairingScript(recovery) {
    const data = [pairingLocales, pairingMethodLabels, pairingStyles, recovery]
        .map(value => JSON.stringify(value).replaceAll('<', '\\u003c')).join(',');
    return `(${definePairingElement.toString()})(${mountPairing.toString()},${data});`;
}
