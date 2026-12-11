export async function mountClient(ctx, container) {
    const mounted = ctx.inject(['uiRenderer'], (scope) => {
        scope.effect(() => scope.uiRenderer.mount(container), 'web boot: application mount');
    });
    await mounted;
}
