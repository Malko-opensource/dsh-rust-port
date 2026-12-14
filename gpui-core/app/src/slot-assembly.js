export function buildRenderApp(deps) {
    const { ctx } = deps;
    return () => ctx.slots.renderSlot('root', {});
}
