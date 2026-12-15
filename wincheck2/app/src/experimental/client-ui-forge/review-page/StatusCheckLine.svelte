<!-- Port of CheckLine in client-ui-forge/src/client/review-page/ReviewStatus.tsx: one check; a check with a page opens it. -->
<script>
  import clsx from 'clsx';
  import CheckGlyph from '../CheckGlyph.svelte';
  import { checkTime } from '../overview.svelte.js';
  import forge from '../../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  import overview from '../../../ported/packages/experimental/client-ui-forge/src/client/ChangeRequestOverview.module.css';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { check, openLink, t } = $props();
</script>
{#snippet parts()}<span class={css.statusIcon}><CheckGlyph state={check.state} size={14} /></span><span class={forge.ellipsis}>{check.name}</span><span class={overview.checkTime}>{checkTime(check, t)}</span>{/snippet}
{#if check.url === null}<div class={css.statusLine} data-forge-check-item={check.state}>{@render parts()}</div>{:else}<button type="button" class={clsx(css.statusLine, css.statusLineButton)} data-forge-check-item={check.state} onclick={() => { openLink(check.url); }}>{@render parts()}</button>{/if}
