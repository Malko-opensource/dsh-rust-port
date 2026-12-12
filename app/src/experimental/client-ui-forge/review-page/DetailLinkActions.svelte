<!-- Port of LinkActions in client-ui-forge/src/client/review-page/ReviewDetail.tsx: open, copy, read again; also as a menu. -->
<script module>
  /** How long the copy action shows that it copied, in milliseconds. */
  const COPIED_MS = 1500;
</script>
<script>
  import Menu from '../../../primitives/Menu.svelte';
  import Tooltip from '../../../primitives/Tooltip.svelte';
  import { IconCheckOutlineRegular, IconCopyOutlineRegular, IconEllipsisOutlineRegular } from '../../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import ForgeGlyph from '../ForgeGlyph.svelte';
  import RefreshGlyph from '../RefreshGlyph.svelte';
  import { openOnLabel } from '../change-request-card.js';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  // `onRefresh` reads the status again; a promise it returns settles when the read ends.
  let { url, forge, actions, onRefresh, t } = $props();
  let open = $state(false);
  let copied = $state(false);
  let refreshing = $state(false);
  $effect(() => {
    if (!copied) return;
    const timer = setTimeout(() => { copied = false; }, COPIED_MS);
    return () => { clearTimeout(timer); };
  });
  const openLabel = $derived(openOnLabel(t, forge?.label ?? null));
  const copy = () => {
    actions.copyLink(url);
    copied = true;
  };
  const refresh = () => {
    refreshing = true;
    void Promise.resolve(onRefresh()).finally(() => { refreshing = false; });
  };
  const items = $derived([
    { id: 'open', label: openLabel },
    { id: 'copy', label: t('change.copy') },
    { id: 'refresh', label: t('reviewPage.refresh') },
  ]);
</script>
{#snippet anchor()}<Tooltip label={t('reviewPage.more')} side="bottom">{#snippet children(attach, events)}<button type="button" class={css.iconButton} aria-label={t('reviewPage.more')} aria-haspopup="menu" aria-expanded={open} use:attach {...events({ onclick: () => { open = !open; } })}><IconEllipsisOutlineRegular size={16} /></button>{/snippet}</Tooltip>{/snippet}
<span class={css.linkActions} data-forge-review-actions=""><Tooltip label={openLabel} side="bottom">{#snippet children(attach, events)}<button type="button" class={css.iconButton} aria-label={openLabel} use:attach {...events({ onclick: () => { actions.openLink(url); } })}><ForgeGlyph forge={forge?.forge ?? null} size={16} /></button>{/snippet}</Tooltip><Tooltip label={t(copied ? 'reviewPage.copied' : 'reviewPage.copyLink')} side="bottom">{#snippet children(attach, events)}<button type="button" class={css.iconButton} aria-label={t('reviewPage.copyLink')} use:attach {...events({ onclick: copy })}>{#if copied}<IconCheckOutlineRegular size={16} className={css.copied} />{:else}<IconCopyOutlineRegular size={16} />{/if}</button>{/snippet}</Tooltip><Tooltip label={t('reviewPage.refresh')} side="bottom" align="end">{#snippet children(attach, events)}<button type="button" class={css.iconButton} aria-label={t('reviewPage.refresh')} use:attach {...events({ onclick: refresh })}><RefreshGlyph busy={refreshing} size={16} /></button>{/snippet}</Tooltip></span><span class={css.moreAction}><Menu {open} onClose={() => { open = false; }} portal align="end" {anchor} {items} onSelect={(id) => {
  open = false;
  if (id === 'open') actions.openLink(url);
  else if (id === 'copy') copy();
  else refresh();
}} /></span>
