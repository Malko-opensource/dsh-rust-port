const packageName = '@deepseek-ai/dsh-experimental-client-ui-stats';

export function observeNativeStatistics(context, publish) {
  if (!globalThis.__TAURI_INTERNALS__ || globalThis.__DSH_TRANSPORT__ !== undefined || !context?.inject) return () => {};
  const fiber = context.inject(['modules'], scope => {
    scope.effect(() => {
      const modules = scope.modules;
      if (!modules?.manifest || !modules.subscribeModules || !modules.entries?.state?.subscribe) return;
      let enabled = false, disposed = false;
      const update = () => {
        if (disposed) return;
        const next = modules.manifest.plugins.some(row => row.id === packageName);
        if (next === enabled) return;
        enabled = next;
        publish(next ? {scope, modules} : undefined);
      };
      // Entry state also settles graph changes whose module was already cached.
      const stopModules = modules.subscribeModules(update);
      const stopEntries = modules.entries.state.subscribe(update);
      update();
      return () => {
        disposed = true;
        stopModules();stopEntries();
        if (enabled) publish(undefined);
      };
    }, 'statistics: native profile');
  });
  return () => { void fiber.dispose(); };
}
