// Generated port of packages/experimental/inspector/src/client/bridge/controller.ts @841f76d (TypeScript types stripped, imports
// pointed at the product's carried copies under app/src/client-modules and app/src/ported). Logic unchanged.
/** Browser Client bridge construction for the Cordis plugin entry. */
import { ClientInspectorSource } from './transport.js';
import { ClientRealmSource } from '../inspection/realm.js';
import { untitledClientLabel } from '../../../../../ported/packages/experimental/inspector/src/client/bridge/locales.ts';
/**
 * Start the browser source transport for one validated Host bootstrap.
 * @param bootstrap - Host-injected endpoint and resource limits.
 * @returns The active reconnecting Client source after its tab identity is claimed.
 */
export async function startInspectorClient(bootstrap) {
    const label = document.title || untitledClientLabel;
    const realmSource = await ClientRealmSource.claim(label);
    try {
        return new ClientInspectorSource(bootstrap, label, undefined, realmSource);
    }
    catch (error) {
        realmSource.close();
        throw error;
    }
}
