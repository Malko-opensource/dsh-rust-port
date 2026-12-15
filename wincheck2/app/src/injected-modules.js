import { getStaticModules } from './static-platform.js';
export function openModules(win, seams) {
    const moduleLoader = win.__ModuleLoader__;
    if (moduleLoader === undefined) {
        throw new Error('web boot: window.__ModuleLoader__ bootstrap facade is missing');
    }
    // A pre-injected transport (the worker preview page) owns bundle and asset
    // bytes; its loadBundle and resolveAsset are the defaults and explicit seams still win. The global
    // is `ClientTransportHooks`, owned by @deepseek-ai/dsh-client-connection;
    // this structural slice reads two optional members without adding a
    // package edge.
    const transport = win.__DSH_TRANSPORT__;
    const modules = moduleLoader.create({
        boot: win.__DSH_BOOT__,
        staticModules: getStaticModules(),
        ...transport?.loadBundle === undefined ? {} : { loadBundle: transport.loadBundle },
        ...transport?.resolveAsset === undefined ? {} : { resolveAsset: transport.resolveAsset },
        ...seams,
    });
    return modules;
}
