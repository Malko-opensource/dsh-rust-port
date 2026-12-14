<!-- Port of HostFailures in client-ui-forge/src/client/review-page/ReviewList.tsx: one notice per host not read. -->
<script>
  import Button from '../../../primitives/Button.svelte';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { failures, copyText, onOpenSettings, t } = $props();
</script>
{#if failures.length > 0}<div class={css.notices}>{#each failures as { forge, host, failure, signIn } (`${forge} ${host}`)}{@const command = failure.code === 'unauthenticated' ? signIn : null}<div class={css.notice} role="status" data-forge-review-failure={host}><span>{failure.code === 'unauthenticated' ? t('reviewPage.signIn', { host }) : t('reviewPage.listFailed', { host, message: failure.code === 'rate-limited' ? t('change.failure.rateLimited') : failure.message })}</span>{#if command !== null}<span class={css.noticeCommand}><code>{command}</code></span>{/if}{#if command !== null || onOpenSettings !== undefined}<span class={css.noticeActions}>{#if command !== null}<Button size="sm" variant="outline" onClick={() => { copyText(command); }}>{t('signin.copy')}</Button>{/if}{#if onOpenSettings !== undefined}<Button size="sm" variant="outline" onClick={onOpenSettings}>{t('reviewPage.hostSettings')}</Button>{/if}</span>{/if}</div>{/each}</div>{/if}
