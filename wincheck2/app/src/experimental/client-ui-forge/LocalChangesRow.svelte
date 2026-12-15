<!-- Port of LocalChangesRow in client-ui-forge/src/client/EnvironmentRows.tsx: the size of the branch's changes and its menu. -->
<script>
  import Menu from '../../primitives/Menu.svelte';
  import { IconEllipsisOutlineRegular, IconFilesDiffOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { openChangeRequestOf } from '../../client-modules/packages/experimental/client-ui-forge/src/client/status.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  let { usePanel, dismissOverlay, viewLocalChanges, createChangeRequest, t } = $props();
  const local = $derived(usePanel(snapshot => snapshot.state?.local ?? null));
  const creatable = $derived(usePanel(snapshot => snapshot.state !== null && snapshot.state.repository !== null
    && openChangeRequestOf(snapshot.state) === undefined));
  const inCheckout = $derived(usePanel(snapshot => snapshot.state?.checkout.state === 'ready'));
  let open = $state(false);
  const totals = $derived.by(() => {
    let additions = 0;
    let deletions = 0;
    for (const file of local?.files ?? []) {
      additions += file.additions;
      deletions += file.deletions;
    }
    return { additions, deletions };
  });
  const count = $derived(local?.files.length ?? 0);
  const view = () => {
    viewLocalChanges();
    dismissOverlay();
  };
</script>
{#snippet anchor()}<button type="button" aria-label={t('changes.local.actions')} aria-haspopup="menu" aria-expanded={open} onclick={() => { open = !open; }}><IconEllipsisOutlineRegular /></button>{/snippet}
{#if inCheckout}<div class={css.envRow} data-session-panel-row="" data-forge-local=""><button type="button" data-row-part="body" aria-label={local === null ? t('changes.local.title') : t('changes.local.viewAria', { count, added: totals.additions, deleted: totals.deletions })} onclick={view}><span data-row-part="icon" aria-hidden="true"><IconFilesDiffOutlineRegular size={16} /></span><span data-row-part="content">{count === 0 ? t('changes.local.title') : t('changes.local.summary', { count })}</span></button><!-- Without a fork point the `branch` scope has no size; the view still shows the other scopes and takes a base. -->{#if local !== null}<span data-row-part="trailing"><span class={css.diff}><span class={css.added}>{`+${String(totals.additions)}`}</span><span class={css.deleted}>{`−${String(totals.deletions)}`}</span></span></span>{/if}<span data-row-part="menu"><Menu {open} onClose={() => { open = false; }} portal align="end" {anchor} items={[{ id: 'view', label: t('change.viewChanges') }, ...creatable ? [{ id: 'create', label: t('changes.local.create') }] : []]} onSelect={(id) => {
  open = false;
  if (id === 'create') createChangeRequest();
  else view();
}} /></span></div>{/if}
