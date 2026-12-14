import { Context as CordisContext } from "../../../../../../ported/vendor/cordis/src/index.js";
const kScope = Symbol('dsh.client.scope');
function agentScope() { }
export function createScope(ctx, key) {
    const fiber = ctx.plugin(agentScope);
    const identity = { sessionId: key };
    const scoped = fiber.ctx.extend({
        [kScope]: identity,
        [CordisContext.filter](listenerCtx) {
            const tag = scopeIdentityOf(listenerCtx);
            return tag === undefined || tag === identity;
        },
    });
    return {
        fiber,
        ctx: scoped,
    };
}
export function scopeOf(ctx) {
    return scopeIdentityOf(ctx)?.sessionId;
}
export function scopeIdentityOf(ctx) {
    return ctx[kScope];
}
