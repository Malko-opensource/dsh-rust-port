<!-- Port of FinishedRow in client-ui-forge/src/client/ChangeRequestCard.tsx: the merged or closed fact with its time. -->
<script>
  import ChangeRequestGlyph from './ChangeRequestGlyph.svelte';
  import RowParts from './RowParts.svelte';
  import { finished } from './change-request-card.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  let { snapshot, now, t } = $props();
</script>
{#snippet glyph()}<ChangeRequestGlyph tone={snapshot.state} tinted={false} size={16} />{/snippet}
<div class={css.row}><RowParts label={undefined} icon={glyph} value={finished(snapshot, now, t)} tone={snapshot.state} opens={false} /></div>
