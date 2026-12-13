<!-- Port of SettingsRow (packages/client/ui-action-cards/src/client/SettingsRow.tsx @ 841f76d): the General settings
     row of the switch that offers action cards. It renders the accepted Host value; a refused or failed write keeps it
     and shows an error. `useCardSettings` reads the `action-cards` config form snapshot. -->
<script>
  import Button from '../primitives/Button.svelte';
  import Switch from '../primitives/Switch.svelte';
  import Tooltip from '../primitives/Tooltip.svelte';
  import { IconInfoOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-action-cards/src/client/SettingsRow.module.css';
  let { useCardSettings, setEnabled, t } = $props();
  const settings = $derived(useCardSettings(value => value));
  let busy = $state(false);
  let failed = $state(false);
  function change(enabled) {
    failed = false;
    busy = true;
    void setEnabled(enabled).then((accepted) => { failed = !accepted; }, () => { failed = true; })
      .finally(() => { busy = false; });
  }
</script>
<div class={css.row}><div><div class={css.title}>{t('settings.title')}</div><div class={css.description}><span>{t('settings.description')}</span><Tooltip
  label={t('settings.details')} side="bottom" delayMs={300} maxWidth={300} portal openOnClick>{#snippet children(attach, events)}<Button variant="ghost"
  size="sm" className={css.infoButton} aria-label={t('settings.detailsLabel')} {attach} {...events({})}><IconInfoOutlineRegular size={11}
  aria-hidden="true" /></Button>{/snippet}</Tooltip></div>{#if failed}<div role="alert">{t('settings.error')}</div>{/if}</div><Switch
  checked={settings.value?.enabled === true} label={t('settings.title')} disabled={busy || settings.status !== 'ready' || !settings.writable}
  onChange={change} /></div>
