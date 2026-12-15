// Vite loads the plugin styles before the host mounts its registered views.
const plugin = await import('./sidebar-browser-plugin.js');
const native = await import('./native-browser-page.js');
export const inject = plugin.inject;
export function apply(ctx) { return plugin.apply(ctx, native.createNativePage); }
