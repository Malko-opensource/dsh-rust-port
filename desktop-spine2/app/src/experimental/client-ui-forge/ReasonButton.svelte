<!-- Port of client-ui-forge/src/client/ReasonButton.tsx: info button whose tooltip gives a failure's reason. -->
<script>
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { IconInfoOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  let { reason, label } = $props();
</script>
<Tooltip label={reason} side="bottom" align="end" delayMs={500} maxWidth={320} openOnClick portal>{#snippet children(attach, events)}<button type="button" class={css.reason} aria-label={label} data-forge-reason="" use:attach {...events({})}><IconInfoOutlineRegular size={16} /></button>{/snippet}</Tooltip>
