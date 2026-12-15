<!-- Port of client-ui-forge/src/client/ViewOptionsMenu.tsx: the changes toolbar's More menu with the view controls a narrow toolbar folds. -->
<script>
  import clsx from 'clsx';
  import Menu from '../../primitives/Menu.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { IconEllipsisOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { foldOf } from '../../ported/packages/experimental/client-ui-forge/src/client/toolbar-fold.ts';
  import { lensEntries, lensOfRow, NO_LENS } from './LensFilter.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangesTab.module.css';
  // `options.plugins` is a snippet taking the close action, standing for the original's `(close) => ReactNode`.
  let { options, visible, t } = $props();
  let fold = $state(null);
  const open = $derived(visible && fold !== null);
  const entries = $derived.by(() => {
    const entries = [];
    if (fold !== null) {
      entries.push(
        { id: 'expansion', label: t(options.anyExpanded ? 'diff.collapseAll' : 'diff.expandAll'), disabled: !options.hasFiles },
        { id: 'split', label: t('diff.splitAria') },
        { id: 'wrap', label: t('diff.wrapAria') },
      );
      if (fold >= 2 && options.hideTests !== undefined) entries.push({ type: 'separator', id: 'tests-separator' }, { id: 'tests', label: t('tests.hide') });
      if (fold >= 2 && options.lenses.length > 0) entries.push({ type: 'separator', id: 'lens-separator' }, ...lensEntries(options.lenses, t));
      if (fold >= 3) entries.push({ type: 'separator', id: 'refresh-separator' }, { id: 'refresh', label: t('diff.refresh') });
    }
    return entries;
  });
  const selected = $derived([options.split && 'split', options.wrap && 'wrap', options.hideTests === true && 'tests', options.lenses.length > 0 && NO_LENS]
    .filter(item => item !== false));
  const run = (id) => {
    const lens = lensOfRow(id);
    if (lens !== undefined) {
      options.chooseLens(lens);
      return;
    }
    switch (id) {
      case 'expansion': options.toggleExpansion(); break;
      case 'split': options.toggleSplit(); break;
      case 'wrap': options.toggleWrap(); break;
      case 'tests': options.toggleTests(); break;
      case 'refresh': options.refresh(); break;
      default: break;
    }
  };
  const close = () => { fold = null; };
</script>
{#snippet anchor()}<Tooltip label={t('diff.moreOptions')} side="bottom" delayMs={500}>{#snippet children(attach, events)}<button type="button" class={clsx(css.tool, css.more)} aria-label={t('diff.moreOptions')} aria-haspopup="menu" aria-expanded={open} data-forge-view-options="" use:attach {...events({ onclick: (event) => { fold = fold === null ? foldOf(event.currentTarget) : null; } })}><IconEllipsisOutlineRegular /></button>{/snippet}</Tooltip>{/snippet}
{#snippet plugins()}{#if fold !== null}<div class={css.menuPlugins}>{@render options.plugins(close)}</div>{/if}{/snippet}
<Menu {open} portal dense align="end" autoFocus items={entries} selectedIds={selected} onClose={close} onSelect={(id) => { fold = null; run(id); }} {anchor} children={plugins} />
