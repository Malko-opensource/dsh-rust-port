<!-- Port of client-ui-forge/src/client/RefreshGlyph.tsx: refresh glyph that turns while a refresh runs. -->
<script>
  import { IconRefreshOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/RefreshGlyph.module.css';
  let { busy, size } = $props();
  // Set when a turn starts and cleared at the first turn boundary after `busy` ends.
  let turning = $state(false);
</script>
<span class={css.glyph} data-turning={busy || turning ? '' : undefined} onanimationstart={() => { turning = true; }} onanimationiteration={() => { if (!busy) turning = false; }}><IconRefreshOutlineRegular {size} /></span>
