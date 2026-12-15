import { isLoopbackHostname } from "../../../../../ported/packages/client/connection/src/loopback-hostname.ts";
function header(headers, name) {
    if (headers instanceof Headers)
        return headers.get(name) ?? undefined;
    const value = headers[name];
    return typeof value === 'string' ? value : undefined;
}
function parseAuthority(authority, scheme = 'http:') {
    try {
        return new URL(`${scheme}//${authority}`);
    }
    catch {
        return undefined;
    }
}
export function assertTrustedAuthority(entry) {
    const entryUrl = parseAuthority(entry);
    if (entryUrl !== undefined && canonicalAuthority(entry, entryUrl) === entry.toLowerCase())
        return;
    throw new Error(`client-connection: trustedHosts entry ${JSON.stringify(entry)} is not a bare host[:port] authority`);
}
function canonicalAuthority(entry, entryUrl) {
    const port = entryUrl.port !== '' ? entryUrl.port : new URL(`${entryUrl.protocol === 'http:' ? 'https:' : 'http:'}//${entry}`).port;
    return port === '' ? entryUrl.hostname : `${entryUrl.hostname}:${port}`;
}
function isTrustedAuthority(hostUrl, trustedHosts, protocol) {
    return trustedHosts.some((entry) => {
        const entryUrl = parseAuthority(entry, protocol);
        if (entryUrl === undefined)
            return false;
        return canonicalAuthority(entry, entryUrl) === entryUrl.hostname
            ? entryUrl.hostname === hostUrl.hostname
            : entryUrl.host === hostUrl.host;
    });
}
export function isRemoteAuthority(entry) {
    const url = parseAuthority(entry);
    return url === undefined || !isLoopbackHostname(url.hostname);
}
function isBindAddressAuthority(hostUrl, bindHost) {
    if (bindHost === undefined)
        return false;
    const zoneAt = bindHost.indexOf('%');
    const address = zoneAt === -1 ? bindHost : bindHost.slice(0, zoneAt);
    const bindUrl = parseAuthority(address.includes(':') ? `[${address}]` : address);
    return bindUrl !== undefined && bindUrl.hostname === hostUrl.hostname;
}
export function isTrustedApiRequest(request, trustedHosts, bindHost, protocol = 'http:') {
    const host = header(request.headers, 'host');
    if (host === undefined)
        return false;
    const hostUrl = parseAuthority(host, protocol);
    if (hostUrl === undefined)
        return false;
    if (!isLoopbackHostname(hostUrl.hostname)
        && !isTrustedAuthority(hostUrl, trustedHosts, protocol)
        && !isBindAddressAuthority(hostUrl, bindHost))
        return false;
    if (header(request.headers, 'sec-fetch-site') === 'cross-site')
        return false;
    const origin = header(request.headers, 'origin');
    if (origin === undefined)
        return true;
    return isSameAuthorityOrigin(origin, host);
}
function isSameAuthorityOrigin(origin, host) {
    let originUrl;
    try {
        originUrl = new URL(origin);
    }
    catch {
        return false;
    }
    const scheme = originUrl.protocol === 'https:' ? 'https:'
        : originUrl.protocol === 'http:' ? 'http:'
            : undefined;
    if (scheme === undefined)
        return false;
    const hostUrl = parseAuthority(host, scheme);
    return hostUrl !== undefined && originUrl.host === hostUrl.host;
}
