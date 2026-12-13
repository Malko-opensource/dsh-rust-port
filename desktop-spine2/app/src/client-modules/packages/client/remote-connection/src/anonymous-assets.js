import { renderPairingScript } from "./anonymous/index.js";
export function registerAnonymousPairing(ctx, recovery) {
    const script = renderPairingScript(recovery);
    ctx.effect(() => ctx.webServer.register({
        kind: 'exact', path: '/pairing/client.js', auth: 'anonymous',
        handler(request, response) {
            if (request.method !== 'GET' && request.method !== 'HEAD') {
                response.writeHead(405, { allow: 'GET, HEAD' });
                response.end();
                return;
            }
            response.writeHead(200, {
                'content-type': 'text/javascript; charset=utf-8', 'cache-control': 'no-store', 'x-content-type-options': 'nosniff',
            });
            response.end(request.method === 'HEAD' ? undefined : script);
        },
    }));
}
