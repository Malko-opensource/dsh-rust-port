
import { DESKTOP_IPC } from "./browser-ipc.js";
/** @returns browser operations that expose neither IPC nor Electron objects. */
export function createDesktopBrowserBridge(ipcRenderer) {
    const listeners = new Map();
    ipcRenderer.on(DESKTOP_IPC.browserOpenRequested, (_event, request) => {
        if (typeof request !== 'object' || request === null || !('lease' in request) || !('url' in request)
            || typeof request.lease !== 'string' || typeof request.url !== 'string')
            return;
        const callbacks = listeners.get(request.lease);
        if (callbacks === undefined)
            return;
        for (const callback of [...callbacks]) {
            try {
                callback(request.url);
            }
            catch (error) {
                console.error('Desktop browser link handler failed', error);
            }
        }
    });
    return {
        acquire: workspace => ipcRenderer.invoke("dsh-desktop:browser-acquire", workspace),
        release: lease => ipcRenderer.invoke("dsh-desktop:browser-release", lease),
        onOpenRequested(lease, listener) {
            let callbacks = listeners.get(lease);
            if (callbacks === undefined) {
                callbacks = new Set();
                listeners.set(lease, callbacks);
            }
            callbacks.add(listener);
            return () => {
                callbacks.delete(listener);
                if (callbacks.size === 0 && listeners.get(lease) === callbacks)
                    listeners.delete(lease);
            };
        },
    };
}
