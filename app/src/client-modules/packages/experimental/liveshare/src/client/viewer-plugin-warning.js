const announced = new Set();
function pluginOf(input) {
    let url;
    try {
        url = new URL(input instanceof Request ? input.url : String(input), location.href);
    }
    catch {
        return undefined;
    }
    if (url.origin !== location.origin || !url.pathname.startsWith('/api/'))
        return undefined;
    const plugin = url.pathname.split('/')[2];
    return plugin === undefined || plugin === '' ? undefined : plugin;
}
function pluginOfEndpoint(endpoint) {
    const plugin = endpoint.split('/')[0];
    return plugin === undefined || plugin === '' ? undefined : plugin;
}
async function ownerRouteRefused(response) {
    if (response.status !== 403)
        return false;
    try {
        const body = await response.clone().json();
        return typeof body === 'object' && body !== null && body.error === 'owner-route-not-shared';
    }
    catch {
        return false;
    }
}
function isOwnerRouteFailure(error) {
    if (error instanceof Error && error.message.includes('owner-route-not-shared'))
        return true;
    return typeof error === 'object' && error !== null
        && JSON.stringify(error).includes('owner-route-not-shared');
}
function showNotice(document, plugin, t) {
    const notice = document.createElement('div');
    notice.setAttribute('role', 'status');
    notice.dataset.livesharePluginWarning = plugin;
    notice.style.cssText = [
        'position:fixed', 'right:16px', 'bottom:16px', 'z-index:1000',
        'max-width:360px', 'padding:10px 12px', 'border-radius:8px',
        'background:var(--dsw-alias-bg-elevated,#fff)', 'color:var(--dsw-alias-label-primary,#111)',
        'border:1px solid var(--dsw-alias-border-l2,#ddd)', 'box-shadow:0 6px 20px rgba(0,0,0,.16)',
        'font-size:12px', 'line-height:1.45',
    ].join(';');
    notice.textContent = t('viewer.pluginUnsupported', { plugin });
    document.body.append(notice);
    const close = document.createElement('button');
    close.type = 'button';
    close.textContent = '×';
    close.setAttribute('aria-label', t('viewer.dismiss'));
    close.style.cssText = 'margin-left:8px;border:0;background:none;color:inherit;cursor:pointer';
    close.addEventListener('click', () => { notice.remove(); });
    notice.append(close);
}
export function reportViewerPluginWarning(document, plugin, t) {
    if (announced.has(plugin))
        return;
    announced.add(plugin);
    showNotice(document, plugin, t);
}
export function installViewerPluginWarnings(document, t) {
    const original = globalThis.fetch;
    const patched = async (input, init) => {
        const response = await original(input, init);
        const plugin = pluginOf(input);
        if (plugin !== undefined && await ownerRouteRefused(response)) {
            reportViewerPluginWarning(document, plugin, t);
        }
        return response;
    };
    globalThis.fetch = patched;
    return () => {
        if (globalThis.fetch === patched)
            globalThis.fetch = original;
        for (const notice of document.querySelectorAll('[data-liveshare-plugin-warning]'))
            notice.remove();
        announced.clear();
    };
}
export function installViewerRpcWarnings(connection, document, t) {
    const rpc = connection.rpc;
    if (rpc === undefined)
        return () => { };
    const original = rpc.call.bind(rpc);
    const patched = async (channel, endpoint, payload, signal) => {
        try {
            const result = await original(channel, endpoint, payload, signal);
            if (!result.ok && isOwnerRouteFailure(result.error)) {
                const plugin = pluginOfEndpoint(endpoint);
                if (plugin !== undefined)
                    reportViewerPluginWarning(document, plugin, t);
            }
            return result;
        }
        catch (error) {
            if (isOwnerRouteFailure(error)) {
                const plugin = pluginOfEndpoint(endpoint);
                if (plugin !== undefined)
                    reportViewerPluginWarning(document, plugin, t);
            }
            throw error;
        }
    };
    try {
        rpc.call = patched;
    }
    catch {
        return () => { };
    }
    return () => {
        if (rpc.call === patched)
            rpc.call = original;
    };
}
