export async function tearDownEntryFiber(entry) {
    const fiber = entry.fiber;
    if (fiber === undefined)
        return;
    const runtime = fiber.runtime;
    if (runtime !== null)
        entry.ctx.registry.delete(runtime.callback);
    while (fiber.inertia !== undefined)
        await fiber.inertia;
    delete entry.fiber;
}
