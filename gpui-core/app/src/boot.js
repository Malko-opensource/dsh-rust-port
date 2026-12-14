/** Browser entry for the Web client. */
import './ported/packages/client/ui-theme/src/styles/brand-font.css';
import { AppWebEntry, applyIndexInjections } from './primary-web-entry.js';
import { createReadyScope, startDesktopReady } from './desktop-ready.js';
import { reportDesktopBootFailure } from './renderer-diagnostics.js';
const desktop = globalThis.dshDesktopBoot;
const reportFailure = reason => { if (!retired)
    reportDesktopBootFailure(desktop, reason); };
const scope = createReadyScope();
let entry, retired = false;
async function retire() {
    if (retired)
        return;
    retired = true;
    window.removeEventListener('pagehide', onHide);
    scope.abort();
    try {
        await entry?.dispose?.();
    }
    finally {
        scope.dispose();
    }
}
function onHide(event) {
    if (!event.persisted)
        void retire().catch(console.error);
}
window.addEventListener('pagehide', onHide);
if (import.meta.hot)
    import.meta.hot.dispose(retire);
try {
    const el = document.getElementById('root');
    if (el === null)
        throw new Error('web app: missing #root');
    entry = new AppWebEntry(el);
    if (desktop !== undefined) {
        const gate = globalThis.__DSH_BOOT_READY__;
        if (gate === undefined)
            throw new Error('desktop web: boot readiness is missing');
        void startDesktopReady(desktop, gate, applyIndexInjections, scope);
    }
    void Promise.resolve(entry.run(desktop === undefined ? undefined : reportFailure)).catch(reason => { if (!retired)
        reportFailure(reason); });
}
catch (reason) {
    reportFailure(reason);
}
