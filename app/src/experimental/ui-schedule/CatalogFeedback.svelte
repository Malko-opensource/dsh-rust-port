<!-- Port of packages/client/ui-schedule/src/client/CatalogFeedback.tsx: the catalog's loading and query-failure states
     shared by the task list, the detail, and the task tab. -->
<script>
  import Button from '../../primitives/Button.svelte';
  import StateDot from '../../primitives/StateDot.svelte';
  import { IconWarningOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/client/ui-schedule/src/client/TaskManagerPage.module.css';
  let { status, populated, onRetry, t } = $props();
</script>
{#if status === 'loading' && !populated}<div class={css.empty} role="status" aria-label={t('list.loading')}><StateDot state="ongoing" /></div>{/if}{#if status === 'error'}{#if populated}<div class={css.notice}><p role="alert">{t('list.error')}</p><Button variant="outline" size="sm" onClick={() => { void onRetry(); }}>{t('list.retry')}</Button></div>{:else}<div class={css.empty}><IconWarningOutlineRegular size={24} className={css.emptyGlyph} /><p role="alert" class={css.emptyTitle}>{t('list.error')}</p><Button variant="outline" className={css.emptyAction} onClick={() => { void onRetry(); }}>{t('list.retry')}</Button></div>{/if}{/if}
