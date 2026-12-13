export function apply(ctx) {
    const textures = globalThis.dshDesktop?.textures;
    if (textures !== undefined)
        ctx.provide('sharedTexture', textures);
}
