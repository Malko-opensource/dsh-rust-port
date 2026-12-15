import {mount, unmount} from 'svelte';
import {invoke} from '@tauri-apps/api/core';
import './ported/packages/client/ui-theme/src/styles/design-platform.css';
import './shell/update-dialog.css';
import './shell/shell-theme.js';
import BackgroundNotice from './BackgroundNotice.svelte';

const state=await invoke('shell_notice_status');
const respond=index=>invoke('shell_notice_respond',{revision:state.revision,index});
try {
  const dialog=mount(BackgroundNotice,{target:document.body,props:{state,respond}});
  window.addEventListener('pagehide',()=>{void unmount(dialog);},{once:true});
} catch(error) {
  await respond(state.cancel);
  throw error;
}
