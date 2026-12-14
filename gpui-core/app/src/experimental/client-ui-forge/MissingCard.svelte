<!-- Port of MissingCard in client-ui-forge/src/client/WorktreeProgress.tsx: a removed worktree, restored or left. -->
<script>
  import Button from '../../primitives/Button.svelte';
  import { IconBranchOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import WorktreeSteps from './WorktreeSteps.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/WorktreeProgress.module.css';
  let { created, missing, restoration, waiting, restore, leave, t } = $props();
  let restoring = $state(false);
  let error = $state(null);
  const start = () => {
    restoring = true;
    error = null;
    void restore().then(
      (failure) => { restoring = false; error = failure ?? null; },
      (failure) => { restoring = false; error = failure instanceof Error ? failure.message : String(failure); },
    );
  };
  // The restore this card asked for runs before the Host names its first step.
  const phase = $derived(restoration?.phase ?? (restoring ? 'prepare' : null));
  const steps = $derived([{ phase: 'prepare', label: t('restoration.prepare') }, { phase: 'checkout', label: t('creation.checkout') }]);
</script>
{#if phase !== null}<div class={css.dock} data-forge-missing="" data-forge-restoration={phase}><section class={css.card} aria-label={t('restoration.title')} aria-busy="true"><div class={css.header}><IconBranchOutlineRegular size={14} className={css.glyph} /><span class={css.title}>{t('restoration.title')}</span><span class={css.branch}>{created.branch}</span></div><WorktreeSteps {steps} {phase} failed={false} /></section></div>{:else}<div class={css.dock} data-forge-missing=""><section class={css.card} aria-label={t('missing.title')}><div class={css.header}><IconBranchOutlineRegular size={14} className={css.warning} /><span class={css.title}>{t('missing.title')}</span><span class={css.branch}>{created.branch}</span></div><p class={css.note}>{t(missing.branchExists === null ? 'missing.unknown' : missing.branchExists ? 'missing.kept' : 'missing.recreated', { branch: created.branch })}</p>{#if waiting}<p class={css.note}>{t('missing.waiting')}</p>{/if}{#if error !== null}<p class={css.error}>{error}</p>{/if}<div class={css.footer}><span class={css.actions}><Button size="sm" variant="primary" onClick={start}>{t('missing.restore')}</Button><Button size="sm" variant="ghost" onClick={leave}>{t('missing.leave')}</Button></span></div></section></div>{/if}
