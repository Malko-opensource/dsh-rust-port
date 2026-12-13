import css from "./viewer-status-banner.module.css.js";
const STATUS_ID = 'liveshare-viewer-status';
const STATUS_STEPS = {
    invalid: {
        message: 'viewer.status.invalid',
        hint: 'viewer.status.invalidHint',
        actions: [{ kind: 'directory', label: 'viewer.action.directory' }],
    },
    offline: {
        message: 'viewer.status.offline',
        hint: 'viewer.status.offlineHint',
        actions: [{ kind: 'retry', label: 'viewer.action.retry' }],
    },
    stopped: {
        message: 'viewer.status.stopped',
        hint: 'viewer.status.stoppedHint',
        actions: [{ kind: 'directory', label: 'viewer.action.directory' }],
    },
    expired: {
        message: 'viewer.status.expired',
        hint: 'viewer.status.expiredHint',
        actions: [{ kind: 'directory', label: 'viewer.action.directory' }],
    },
    reauthenticate: {
        message: 'viewer.status.reauthenticate',
        actions: [{ kind: 'sign-in', label: 'viewer.action.signIn' }],
    },
    unavailable: {
        message: 'viewer.status.unavailable',
        hint: 'viewer.status.unavailableHint',
        actions: [{ kind: 'reload', label: 'viewer.action.reload' }],
    },
    connecting: {
        message: 'viewer.status.connecting',
        actions: [],
    },
};
export function mountViewerStatusBanner(doc, onAction, t) {
    const element = doc.createElement('div');
    element.id = STATUS_ID;
    element.className = css.banner ?? '';
    element.setAttribute('role', 'status');
    element.setAttribute('aria-live', 'polite');
    Object.assign(element.style, {
        position: 'fixed',
        left: '50%',
        top: '12px',
        transform: 'translateX(-50%)',
        zIndex: '2147483000',
        maxWidth: 'min(640px, calc(100vw - 32px))',
        padding: '12px 16px',
        borderRadius: '10px',
        font: '13px/1.5 system-ui, sans-serif',
        textAlign: 'center',
        display: 'none',
    });
    const listeners = [];
    doc.body.append(element);
    const clear = () => {
        for (const remove of listeners.splice(0))
            remove();
        element.replaceChildren();
    };
    return {
        update(status) {
            clear();
            if (status === 'ready') {
                element.style.display = 'none';
                return;
            }
            const step = STATUS_STEPS[status];
            const message = doc.createElement('div');
            message.id = 'liveshare-viewer-status-message';
            message.textContent = t(step.message);
            element.append(message);
            if (step.hint !== undefined) {
                const hint = doc.createElement('div');
                hint.id = 'liveshare-viewer-status-hint';
                hint.style.opacity = '0.8';
                hint.style.fontSize = '12px';
                hint.style.marginTop = '2px';
                hint.textContent = t(step.hint);
                element.append(hint);
            }
            for (const action of step.actions) {
                const button = doc.createElement('button');
                button.type = 'button';
                button.dataset.liveshareAction = action.kind;
                button.textContent = t(action.label);
                button.style.marginTop = '8px';
                button.style.cursor = 'pointer';
                const click = () => { onAction(action.kind); };
                button.addEventListener('click', click);
                listeners.push(() => { button.removeEventListener('click', click); });
                element.append(button);
            }
            element.style.display = 'block';
        },
        dispose() {
            clear();
            element.remove();
        },
    };
}
