<script>
  import SlotEntry from './SlotEntry.svelte';
  import {snapshot} from './sidebar-snapshot.js';
  let {record,slotHost,ctx,entry,tab,layout,selected,title=false}=$props();
  const held=$derived(ctx.sidebarRight.tabDomain.occurrence(record.id,tab));
  const context=$derived({
    tabId:tab.id, title, fullscreen:layout.mode==='fullscreen' || document.documentElement.clientWidth<768,
    active:selected,signal:held.signal,actions:held.tabActions,
    useStore:select=>select(snapshot(record.store)),useTabNavigation:()=>snapshot(held.navigation),
    shortcuts:snapshot(ctx.shortcuts.catalog)
  });
</script>
<SlotEntry host={slotHost} slotKey={title ? 'sidebar.right.pane.tab.title' : 'sidebar.right.pane.tab'}
  binding={record.binding} {entry} owner={{}} hookContext={context} hasHookContext/>
