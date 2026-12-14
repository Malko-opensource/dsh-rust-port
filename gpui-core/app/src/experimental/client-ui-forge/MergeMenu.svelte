<!-- Port of MergeMenu in client-ui-forge/src/client/ChangeRequestCard.tsx: the merge (or automatic merge) button and its menu. -->
<script>
  import { untrack } from 'svelte';
  import clsx from 'clsx';
  import Button from '../../primitives/Button.svelte';
  import Menu from '../../primitives/Menu.svelte';
  import MenuItemButton from '../../primitives/MenuItemButton.svelte';
  import { IconClockOutlineRegular, IconTriangleRightFillRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  let { snapshot, name, usual, busy, auto = false, onMerge, t } = $props();
  let open = $state(false);
  let confirmedHead = $state(untrack(() => snapshot.headSha));
  let chosen = $state(untrack(() => usual));
  const stale = $derived(confirmedHead !== snapshot.headSha);
  // The methods can change between polls; a choice the repository no longer allows falls back to the usual one.
  const method = $derived(snapshot.mergeMethods.find(item => item === chosen) ?? usual);
  const close = () => { open = false; };
  const base = $derived(snapshot.baseBranch);
  const items = $derived([
    { type: 'label', id: 'title', text: t(auto ? 'change.autoMergeTitle' : 'change.mergeTitle', { name, base }) },
    ...snapshot.mergeMethods.map(item => ({ id: item, label: (anchor) => methodLabel(anchor, () => item) })),
  ]);
</script>
{#snippet methodLabel(item)}<span class={css.method}><span>{t(`change.mergeMethod.${item}`)}</span><span class={css.methodNote}>{t(`change.mergeNote.${item}`, { base })}</span></span>{/snippet}
{#snippet anchor()}<Button size="sm" variant={auto ? 'outline' : 'primary'} className={clsx(css.primaryAction, auto ? css.autoMergeAction : css.mergeAction)} aria-haspopup="menu" aria-expanded={open} disabled={busy} onClick={() => {
  if (!open) confirmedHead = snapshot.headSha;
  open = !open;
}}>{#if auto}<IconClockOutlineRegular size={14} />{/if}{t(auto ? 'change.autoMerge' : 'change.merge')}<IconTriangleRightFillRegular size={10} className={clsx(css.mergeCaret, open && css.mergeCaretOpen)} /></Button>{/snippet}
{#snippet confirm()}<MenuItemButton separatorBefore disabled={stale} onSelect={() => { close(); onMerge(method, confirmedHead); }}>{t(stale ? 'change.mergeChanged' : auto ? 'change.autoMergeConfirm' : 'change.mergeConfirm')}</MenuItemButton>{/snippet}
<Menu {open} onClose={close} portal align="end" {anchor} {items} selectedId={method} onSelect={(id) => { chosen = id; }} children={confirm} />
