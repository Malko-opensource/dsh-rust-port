import { RemoteError, remoteErrorOf } from "../../../../../../gateway/protocol/index.js";
export const SIDECHAT_ADDRESS = 'dsh-resource://sidechat/session/';
export function sidechatAddress(id) {
    return `${SIDECHAT_ADDRESS}${encodeURIComponent(id)}`;
}
export function parseSidechatAddress(address) {
    if (!address.startsWith(SIDECHAT_ADDRESS))
        return undefined;
    const encoded = address.slice(SIDECHAT_ADDRESS.length);
    if (encoded === '' || /[/?#]/u.test(encoded))
        return undefined;
    try {
        return decodeURIComponent(encoded);
    }
    catch (_invalidEncoding) {
        return undefined;
    }
}
export function sidechatResourceProvider(sessions) {
    return {
        protocol: 'sidechat',
        async *open(address, { signal }) {
            const id = parseSidechatAddress(address);
            if (id === undefined) {
                yield { ok: false, error: new RemoteError('gateway/bad-request', `sidechat: invalid resource address "${address}"`, {}) };
                return;
            }
            if (signal.aborted)
                return;
            let reference;
            try {
                reference = sessions.retain(id, { source: 'sidechat', facets: { conversation: true }, signal });
            }
            catch (error) {
                yield { ok: false, error: remoteErrorOf(error)
                        ?? new RemoteError('gateway/internal', error instanceof Error ? error.message : String(error), {}) };
                return;
            }
            try {
                yield { ok: true, value: reference };
                await new Promise((resolve) => {
                    if (signal.aborted)
                        resolve();
                    else
                        signal.addEventListener('abort', () => { resolve(); }, { once: true });
                });
            }
            finally {
                reference.release();
            }
        },
    };
}
