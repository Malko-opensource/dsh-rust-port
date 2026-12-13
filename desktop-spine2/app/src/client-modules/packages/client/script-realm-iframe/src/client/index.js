import { createIFrameScriptRealmFactory } from "./iframe.js";
export const name = 'script-realm-iframe';
export const inject = ['scriptRealms'];
export function apply(ctx) {
    ctx.scriptRealms.register('iframe', createIFrameScriptRealmFactory({ document }));
}
