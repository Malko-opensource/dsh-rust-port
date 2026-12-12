<script>
  let {presentation,text,running,dismissOverlay,phase,hero}=$props();
</script>
<button type="button" data-owner={presentation ?? text} data-phase={phase} data-hero={hero} data-running={running} onclick={dismissOverlay}>{presentation ?? text}</button>
