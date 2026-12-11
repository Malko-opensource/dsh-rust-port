import '../ported/packages/client/ui-theme/src/styles/design-platform.css';
import '../ported/packages/client/ui-theme/src/styles/gradient-shadow-text.css';
import { mount, unmount, flushSync } from 'svelte';
import '../shell/shell-theme.js';
import Welcome from './WelcomePage.svelte';
import './welcome.css';
import '../welcome-window.css';
const container = document.getElementById('root');
if (container === null)
    throw new Error('desktop welcome: missing root');
const root = flushSync(() => mount(Welcome, { target: container, props: { api: window.dshWelcome } }));
let retired = false;
function retire() {
    if (retired)
        return;
    retired = true;
    window.removeEventListener('pagehide', retire);
    return unmount(root);
}
window.addEventListener('pagehide', retire, { once: true });
if (import.meta.hot)
    import.meta.hot.dispose(retire);
