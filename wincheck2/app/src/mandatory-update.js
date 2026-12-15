import {mount, unmount} from 'svelte';
import './ported/packages/client/ui-theme/src/styles/design-platform.css';
import './shell/update-dialog.css';
import './shell/shell-theme.js';
import MandatoryUpdate from './MandatoryUpdate.svelte';

const view = mount(MandatoryUpdate, {target:document.body});
window.addEventListener('pagehide', () => { void unmount(view); }, {once:true});
