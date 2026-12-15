<!-- Port of MergeRow in client-ui-forge/src/client/ChangeRequestOverview.tsx: the merge state, and the branch update menu. -->
<script>
  import { untrack } from 'svelte';
  import clsx from 'clsx';
  import Menu from '../../primitives/Menu.svelte';
  import MenuItemButton from '../../primitives/MenuItemButton.svelte';
  import RowParts from './RowParts.svelte';
  import { createBusy } from './overview.svelte.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  import overview from '../../ported/packages/experimental/client-ui-forge/src/client/ChangeRequestOverview.module.css';
  // icon is a snippet.
  let { entry, snapshot, icon, value, tone, updateBranch, t } = $props();
  let open = $state(false);
  let confirmedHead = $state(untrack(() => snapshot.headSha));
  const usual = $derived(snapshot.branchUpdates[0] ?? 'merge');
  let chosen = $state(untrack(() => snapshot.branchUpdates[0] ?? 'merge'));
  const busy = createBusy();
  const behind = $derived(snapshot.branchUpdates.length > 0);
  const text = $derived(behind ? `${value} · ${t('branch.behind', { base: snapshot.baseBranch })}` : value);
  const stale = $derived(confirmedHead !== snapshot.headSha);
  const method = $derived(snapshot.branchUpdates.find(item => item === chosen) ?? usual);
  const base = $derived(snapshot.baseBranch);
  const items = $derived([
    { type: 'label', id: 'title', text: t('branch.updateTitle', { head: snapshot.headBranch, base }) },
    ...snapshot.branchUpdates.map(item => ({ id: item, label: (anchor) => methodLabel(anchor, () => item) })),
  ]);
</script>
{#snippet methodLabel(item)}<span class={css.method}><span>{t(`branch.method.${item}`)}</span><span class={css.methodNote}>{t(`branch.note.${item}`, { base })}</span></span>{/snippet}
{#snippet action()}<span class={overview.action}>{t('branch.update')}</span>{/snippet}
{#snippet anchor()}<button type="button" class={clsx(css.row, css.rowButton)} aria-haspopup="menu" aria-expanded={open} disabled={busy.busy} data-forge-update-branch="" onclick={() => {
  if (!open) confirmedHead = snapshot.headSha;
  open = !open;
}}><RowParts label={t('change.row.merge')} {icon} value={text} {tone} opens trailing={action} /></button>{/snippet}
{#snippet confirm()}<MenuItemButton separatorBefore disabled={stale} onSelect={() => {
  open = false;
  const request = { method, headSha: confirmedHead };
  busy.run(() => updateBranch(entry, request));
}}>{t(stale ? 'branch.changed' : 'branch.confirm')}</MenuItemButton>{/snippet}
{#if !behind || updateBranch === undefined}<div class={css.row}><RowParts label={t('change.row.merge')} {icon} value={text} {tone} opens={false} /></div>{:else}<Menu {open} onClose={() => { open = false; }} portal align="end" className={overview.rowAnchor} {items} selectedId={method} onSelect={(id) => { chosen = id; }} {anchor} children={confirm} />{/if}
