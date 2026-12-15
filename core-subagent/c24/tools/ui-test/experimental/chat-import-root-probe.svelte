<!-- Test root owner: declares the sidebar's `sidebar.session.action` HOC seat (ui-sidebar index.ts:108) and renders it
     around a stand-in New-session row, as SidebarRoot does. -->
<script>
  import ForwardSlot from '../../../app/src/ForwardSlot.svelte';
  let { renderSlot } = $props();
</script>
<ForwardSlot request={renderSlot('sidebar.session.action', { wide: true })}>{#snippet children()}<span data-testid="new-session-content">New session</span>{/snippet}</ForwardSlot>
