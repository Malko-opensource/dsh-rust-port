<!-- Port of LensMenu in client-ui-forge/src/client/ReviewControls.tsx: the lens as a menu button, for a toolbar without the file tree. -->
<script>
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewControls.module.css';
  import Menu from '../../primitives/Menu.svelte';
  import { IconChevronDownOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { LENSES, LENS_LABEL } from './review-controls.js';
  let { lens, counts, hideTests, choose, visible, t } = $props();
  let open = $state(false);
  // Like the segment, a disabled lens shows no count, since hidden test files are not counted.
  const items = $derived(LENSES.map((item) => {
    const disabled = item === 'test' && hideTests;
    const text = t(LENS_LABEL[item]);
    const count = disabled ? '' : counts[item];
    return { id: item, disabled, label: (anchor) => lensMenuRow(anchor, () => text, () => count) };
  }));
</script>
{#snippet lensMenuRow(text, count)}<span class={css.menuRow}><span>{text}</span><span class={css.count}>{count}</span></span>{/snippet}
{#snippet anchor()}<button type="button" class={css.trigger} aria-haspopup="menu" aria-expanded={visible && open} aria-label={t('lens.menuAria', { lens: t(LENS_LABEL[lens]) })} data-forge-lens-menu={lens} onclick={() => { open = !open; }}>{t(LENS_LABEL[lens])}<IconChevronDownOutlineRegular size={12} /></button>{/snippet}
<Menu open={visible && open} portal dense align="start" autoFocus selectedId={lens} {items} onClose={() => { open = false; }} onSelect={(id) => { open = false; choose(id); }} {anchor} />
