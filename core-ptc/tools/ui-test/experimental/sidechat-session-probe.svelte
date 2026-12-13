<script>
  // Test SessionProvider for the sidechat tab: records the bound child session and renders its children.
  let { session, children, onSession } = $props();
  $effect.pre(() => { onSession?.(session); });
</script>
<section data-session={session.id}>{@render children?.()}</section>
