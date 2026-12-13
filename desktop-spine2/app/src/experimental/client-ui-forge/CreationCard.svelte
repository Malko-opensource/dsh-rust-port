<!-- Port of CreationCard in client-ui-forge/src/client/WorktreeProgress.tsx: the running attempt, or the failed or stopped one. -->
<script module>
  import { branchLabel } from '../../client-modules/packages/experimental/client-ui-forge/src/branch-name.js';
  const CREATION_TITLE = { running: 'creation.title', failed: 'creation.failed', stopped: 'creation.stopped' };
  /** The steps of a creation, which fetches a remote base branch first when it asks to. */
  function creationSteps(creation, t) {
    const from = creation.from === null ? null : branchLabel(creation.from);
    return [
      ...creation.fetch && from !== null ? [{ phase: 'fetch', label: t('creation.fetch', { branch: from }) }] : [],
      { phase: 'prepare', label: t('creation.prepare') },
      { phase: 'checkout', label: t('creation.checkout') },
    ];
  }
</script>
<script>
  import Button from '../../primitives/Button.svelte';
  import { IconBranchOutlineRegular, IconChevronRightOutlineRegular, IconCloseOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import WorktreeNameDialog from './WorktreeNameDialog.svelte';
  import WorktreeSteps from './WorktreeSteps.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/WorktreeProgress.module.css';
  let { creation, open: openRequest, prefix, stop, retry, withdraw, request, t } = $props();
  let open = $state(false);
  let renaming = $state(false);
  const running = $derived(creation.state === 'running');
  const failed = $derived(creation.state === 'failed');
  const title = $derived(t(CREATION_TITLE[creation.state]));
  const name = $derived(openRequest?.name ?? null);
  const from = $derived(openRequest?.from ?? null);
  /** The buttons of a failed or stopped attempt before withdrawing; the first one is the primary action. */
  const waitingActions = $derived.by(() => {
    const again = { key: 'retry', label: t('creation.retry'), act: () => { retry(true); } };
    return creation.state === 'failed' && creation.phase === 'fetch'
      ? [again, { key: 'fetched', label: t('creation.useFetched'), act: () => { retry(false); } }]
      : creation.state === 'failed' && creation.exists && name !== null
        ? [{ key: 'rename', label: t('creation.rename'), act: () => { renaming = true; } }, again]
        : [again];
  });
</script>
{#snippet closeIcon()}<IconCloseOutlineRegular size={14} />{/snippet}
<div class={css.dock} data-forge-creation={running ? creation.phase : creation.state}><section class={css.card} aria-label={title} aria-busy={running}><div class={css.header}><IconBranchOutlineRegular size={14} className={css.glyph} /><span class={css.title}>{title}</span>{#if creation.branch !== null}<span class={css.branch}>{creation.branch}</span>{/if}</div>{#if creation.state !== 'stopped'}<WorktreeSteps steps={creationSteps(creation, t)} phase={creation.phase} {failed} />{/if}{#if open || failed}<dl class={css.details}>{#if creation.branch !== null}<dt>{t('creation.branch')}</dt><dd class={css.code}>{creation.branch}</dd>{/if}<dt>{t('creation.base')}</dt><dd class={css.code}>{creation.from === null ? t('creation.head') : branchLabel(creation.from)}</dd>{#if creation.message !== null}<dt>{t('creation.error')}</dt><dd class={css.message}>{creation.message}</dd>{/if}</dl>{/if}{#if !running}<p class={css.note}>{t('creation.waiting')}</p>{/if}<div class={css.footer}>{#if running}<button type="button" class={css.disclosure} aria-expanded={open} onclick={() => { open = !open; }}><IconChevronRightOutlineRegular size={12} className={open ? css.chevronOpen : css.chevron} />{t('creation.details')}</button>{/if}{#if !running}<span class={css.actions}>{#each waitingActions as action, index (action.key)}<Button size="sm" variant={index === 0 ? 'primary' : 'ghost'} onClick={action.act}>{action.label}</Button>{/each}<Button size="sm" variant="ghost" onClick={withdraw}>{t('creation.skip')}</Button></span>{/if}{#if creation.held}<span class={css.actions}><Button size="sm" variant="ghost" icon={closeIcon} onClick={stop}>{t('creation.cancel')}</Button></span>{/if}</div></section>{#if renaming && name !== null}<WorktreeNameDialog mode="retry" initial={name} {prefix} {from} named submit={async (next) => {
  const result = await request(from, next);
  if (result === 'accepted') retry(true);
  return result;
}} close={() => { renaming = false; }} {t} />{/if}</div>
