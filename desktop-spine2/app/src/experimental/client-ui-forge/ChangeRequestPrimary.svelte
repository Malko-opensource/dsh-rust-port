<!-- Port of ChangeRequestPrimary in client-ui-forge/src/client/ChangeRequestCard.tsx: the merge action of an open change request. -->
<script>
  import clsx from 'clsx';
  import Button from '../../primitives/Button.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { mergeBlockers } from '../../client-modules/packages/experimental/client-ui-forge/src/client/status.js';
  import AutoMergeStatus from './AutoMergeStatus.svelte';
  import MergeMenu from './MergeMenu.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  let { entry, snapshot, name, actions, className = css.footer, blocked = false, t } = $props();
  // One request at a time: the action stays disabled until the previous one settles.
  let busy = $state(false);
  const run = (action) => {
    busy = true;
    void action().finally(() => { busy = false; });
  };
  const usual = $derived(snapshot.mergeMethods[0]);
  const auto = $derived(snapshot.autoMerge);
  const kind = $derived(snapshot.state !== 'open' || snapshot.draft ? null
    : snapshot.mergeReady && usual !== undefined && actions.merge !== undefined ? 'merge'
      : auto?.enabled === true ? 'on'
        : auto?.canEnable === true && usual !== undefined && actions.autoMerge !== undefined ? 'auto'
          : blocked ? 'blocked' : null);
  const cancel = $derived(auto?.canDisable && actions.autoMerge !== undefined ? () => { run(() => actions.autoMerge(entry, { enabled: false })); } : undefined);
  const reason = $derived(mergeBlockers(snapshot).map(key => t(key)).join(t('issues.separator')));
</script>
{#if kind !== null}<div class={className}>{#if kind === 'merge'}<MergeMenu {snapshot} {name} {usual} {busy} {t} onMerge={(method, headSha) => { run(() => actions.merge(entry, { method, headSha })); }} />{:else if kind === 'on'}<AutoMergeStatus {snapshot} autoMerge={auto} {busy} onCancel={cancel} {t} />{:else if kind === 'auto'}<MergeMenu auto {snapshot} {name} {usual} {busy} {t} onMerge={(method, headSha) => { run(() => actions.autoMerge(entry, { enabled: true, method, headSha })); }} />{:else}<Tooltip label={reason} side="bottom" align="end">{#snippet children(attach, events)}<Button size="sm" variant="primary" className={clsx(css.primaryAction, css.mergeAction, css.unavailable)} aria-disabled="true" data-forge-merge-blocked="" {attach} {...events({})}>{t('change.merge')}</Button>{/snippet}</Tooltip>{/if}</div>{/if}
