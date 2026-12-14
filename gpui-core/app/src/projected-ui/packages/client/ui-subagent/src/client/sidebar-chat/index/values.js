export const SUBAGENT_CHAT_ID = '@deepseek-ai/dsh-client-ui-subagent';

export const SUBAGENT_CHAT_ADDRESS = 'dsh-resource://subagentchat/session/';

export function subagentChatAddress(address) {
    const query = new URLSearchParams({
        parent: address.parentSessionId,
        mode: address.mode,
    });
    return `${SUBAGENT_CHAT_ADDRESS}${encodeURIComponent(address.childSessionId)}?${query}`;
}

export function sessionChatAddress(sessionId) {
    return `${SUBAGENT_CHAT_ADDRESS}${encodeURIComponent(sessionId)}`;
}

export function parseSubagentChatAddress(value) {
    let url;
    try {
        url = new URL(value);
    }
    catch (_invalidUrl) {
        return undefined;
    }
    if (url.protocol !== 'dsh-resource:' || url.hostname.toLowerCase() !== 'subagentchat')
        return undefined;
    const parts = url.pathname.split('/').filter(Boolean);
    if (parts.length !== 2 || parts[0] !== 'session')
        return undefined;
    let sessionId;
    try {
        sessionId = decodeURIComponent(parts[1]);
    }
    catch (_invalidEncoding) {
        return undefined;
    }
    if (url.search === '')
        return sessionId;
    const parentSessionId = url.searchParams.get('parent');
    const mode = url.searchParams.get('mode');
    if (parentSessionId === null || parentSessionId === '' || (mode !== 'one-shot' && mode !== 'continuable' && mode !== 'unknown')) {
        return undefined;
    }
    return { parentSessionId: parentSessionId, childSessionId: sessionId, mode };
}
