<!-- Port of ContextMenuApplicationIcon (context-menus.tsx): the application image captured with the resolved action, or
     the native-open glyph once that image failed. -->
<script>
  import { IconRightUpOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';

  let { icon } = $props();
  let failedSource = $state();
</script>

{#if icon.src && icon.src !== failedSource}<img src={icon.src} width={14} height={14} alt="" draggable={false} onerror={() => { failedSource = icon.src; }} />{:else}<IconRightUpOutlineRegular />{/if}
