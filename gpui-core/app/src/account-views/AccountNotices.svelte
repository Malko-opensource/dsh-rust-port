<script>
  import ForwardSlot from '../ForwardSlot.svelte';
  import css from '../ported/packages/client/ui-settings-account/src/client/AccountNotices.module.css';

  let { openSettings, useAccount, renderSlot } = $props();
  const active = $derived(useAccount(account =>
    account.view?.status === 'credential-stored' && !account.desktopOnboardingVisible && !account.onboarding
  ));
  const openAccount = () => openSettings('account');
</script>

<div class={css.root}>
  <ForwardSlot request={renderSlot('settings.launcher.notifications', { active, openAccount })} />
</div>
