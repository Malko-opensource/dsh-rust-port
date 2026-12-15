<!-- Port of EnvironmentSection (packages/client/ui-session-panel/src/client/EnvironmentSection.tsx @ 841f76d): the
     built-in Environment section. Its rows render straight into the section body with the section's owner values, so
     a section without rows renders nothing and the panel hides it. -->
<script>
  import ForwardSlot from '../ForwardSlot.svelte';
  let { presentation, dismissOverlay, renderSlot } = $props();
</script>
<ForwardSlot request={renderSlot('conversation.session.panel.environment.row', { presentation, dismissOverlay })} />
