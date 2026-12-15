<!-- Port of LensFilterMenu in client-ui-forge/src/client/LensFilter.tsx: the changes toolbar's filter lens menu. -->
<script module>
  /** Menu row identity of choosing no lens. */
  export const NO_LENS = 'lens:none';
  /** Menu row identity of choosing a lens. */
  export function lensRowId(id) {
    return `lens:${id}`;
  }
  /** The lens a menu row chooses: its identity, null for no lens, or undefined for a row that chooses no lens. */
  export function lensOfRow(row) {
    if (row === NO_LENS) return null;
    return row.startsWith('lens:') ? row.slice('lens:'.length) : undefined;
  }
  /**
   * The rows that choose a lens: a heading, No lens, and each lens with its count. A lens row's label is a snippet
   * over the row markup, as the original's JSX label.
   */
  export function lensEntries(lenses, t) {
    return [
      { type: 'label', id: 'lens:heading', text: t('filterLens.heading') },
      { id: NO_LENS, label: t('filterLens.none') },
      ...lenses.map(lens => ({ id: lensRowId(lens.id), label: (anchor) => lensRow(anchor, () => lens) })),
    ];
  }
  export { lensRow };
</script>
<script>
  import Menu from '../../primitives/Menu.svelte';
  import {
    IconChevronDownOutlineRegular, IconLayersOutlineRegular, IconLoadingOutlineRegular,
  } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/LensFilter.module.css';
  let { lenses, chosen, run, choose, visible, t } = $props();
  let open = $state(false);
</script>
{#snippet lensRow(lens)}<span class={css.row}><span class={css.rowLabel}>{lens.title}</span><span class={css.rowCount}>{lens.count ?? '—'}</span></span>{/snippet}
{#snippet anchor()}<button type="button" class={css.trigger} aria-haspopup="menu" aria-expanded={visible && open} aria-label={chosen === null ? t('filterLens.aria') : t('filterLens.chosenAria', { lens: chosen.title })} data-active={chosen === null ? undefined : ''} data-forge-filter-lens={chosen?.id ?? ''} onclick={() => { open = !open; }}><IconLayersOutlineRegular size={14} /><span class={css.label}>{chosen === null ? t('filterLens.label') : chosen.title}</span>{#if run.kind === 'running'}<IconLoadingOutlineRegular size={12} className={css.spin} />{#if run.done !== null && run.total !== null}<span class={css.count}>{t('filterLens.progress', { done: String(run.done), total: String(run.total) })}</span>{/if}{:else if chosen?.count !== null && chosen?.count !== undefined}<span class={css.count}>{chosen.count}</span>{/if}<IconChevronDownOutlineRegular size={12} /></button>{/snippet}
<Menu open={visible && open} portal dense align="start" autoFocus items={lensEntries(lenses, t)} selectedId={chosen === null ? NO_LENS : lensRowId(chosen.id)} onClose={() => { open = false; }} onSelect={(row) => {
  open = false;
  const lens = lensOfRow(row);
  if (lens === undefined) return;
  choose(lens);
}} {anchor} />
