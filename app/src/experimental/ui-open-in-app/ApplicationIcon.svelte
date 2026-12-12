<!-- Port of ApplicationIcon (OpenTargetButton.tsx): one application image with a per-image fallback, shared by the main
     and menu buttons. Callers key it by source, as the original does, so a new image gets a fresh failure state. -->
<script>
  import { IconRightUpOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/client/ui-open-in-app/src/client/OpenTargetButton.module.css';

  let { source, size = 14 } = $props();
  let failed = $state(false);
</script>

{#if source === null || failed}<IconRightUpOutlineRegular {size} />{:else}<img src={source} width={size} height={size} class={css.appIcon} alt="" draggable={false} onerror={() => { failed = true; }} />{/if}
