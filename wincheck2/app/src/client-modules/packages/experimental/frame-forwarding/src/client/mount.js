import { FrameForwardingClientService } from "./service.js";
export const inject = ['remote'];
function register(ctx) {
    ctx.provide('frameForwarding', new FrameForwardingClientService(ctx, ctx.sharedTexture));
}
export async function mountFrameForwarding(ctx, contribution) {
    const unmountRemote = await ctx.remote.$mount(contribution);
    const service = ctx.inject(['sharedTexture', 'remote.frameForwarding'], register);
    if (ctx.get('sharedTexture') !== undefined) {
        try {
            await service;
        }
        catch (error) {
            await service.dispose();
            await unmountRemote();
            throw error;
        }
    }
    return async () => { await service.dispose(); await unmountRemote(); };
}
