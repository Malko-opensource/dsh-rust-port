<!-- Port of AutoMergeStatus in client-ui-forge/src/client/ChangeRequestCard.tsx: an automatic merge that is on, and its cancel. -->
<script>
  import clsx from 'clsx';
  import Button from '../../primitives/Button.svelte';
  import Menu from '../../primitives/Menu.svelte';
  import MenuItemButton from '../../primitives/MenuItemButton.svelte';
  import { IconClockOutlineRegular, IconTriangleRightFillRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  let { snapshot, autoMerge, busy, onCancel, t } = $props();
  let open = $state(false);
  const facts = $derived([
    ...autoMerge.method === null ? [] : [t('change.autoMergeMethod', { method: t(`change.mergeMethod.${autoMerge.method}`) })],
    ...autoMerge.enabledBy === null ? [] : [t('change.autoMergeBy', { login: autoMerge.enabledBy })],
  ]);
  const items = $derived([
    { type: 'label', id: 'title', text: t('change.autoMergeOnTitle', { base: snapshot.baseBranch }) },
    ...facts.length === 0 ? [] : [{ type: 'label', id: 'facts', text: facts.join(' · ') }],
  ]);
  const close = () => { open = false; };
</script>
{#snippet anchor()}<Button size="sm" variant="outline" className={clsx(css.primaryAction, css.autoMergeAction)} data-forge-auto-merge="on" aria-haspopup="menu" aria-expanded={open} disabled={busy} onClick={() => { open = !open; }}><IconClockOutlineRegular size={14} />{t('change.autoMergeOn')}<IconTriangleRightFillRegular size={10} className={clsx(css.mergeCaret, open && css.mergeCaretOpen)} /></Button>{/snippet}
{#snippet cancel()}{#if onCancel !== undefined}<MenuItemButton separatorBefore onSelect={() => { close(); onCancel(); }}>{t('change.autoMergeCancel')}</MenuItemButton>{/if}{/snippet}
<Menu {open} onClose={close} portal align="end" {anchor} {items} onSelect={close} children={cancel} />
