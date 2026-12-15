<!-- Port of client-ui-cot-translation/src/client/TranslationSettings.tsx: provider, language, and external-service
     disclosure on the Plugins page; staged preferences and which text leaves the Host. -->
<script>
  import Button from '../../primitives/Button.svelte';
  import SettingsForm from '../../primitives/SettingsForm.svelte';
  import Tag from '../../primitives/Tag.svelte';
  import SettingsValueField from '../../primitives/SettingsValueField.svelte';
  import ControlId from './ControlId.svelte';
  import css from '../../ported/packages/experimental/client-ui-cot-translation/src/client/Translation.module.css';
  import { formLabels } from '../../client-modules/packages/experimental/client-ui-cot-translation/src/client/locales.js';
  let props = $props();
  const t = $derived(props.t);
  function providerLabel(provider) {
    switch (provider) {
      case 'bing': return t('bing');
      case 'google': return t('google');
      case 'deepseek-account': return t('deepseekAccount');
      case 'deepseek-official': return t('deepseekOfficial');
      default: return provider;
    }
  }
  // The original's two useId() calls, both owned here so they persist while SettingsForm unmounts its fields: this
  // component's $props.id() and a second one bound out of ControlId, rendered outside the SettingsForm branch.
  const providerId = $props.id();
  let languageId = $state();
  const state = $derived(props.useTranslationForm(value => value));
  const availableProviders = $derived(props.useAvailableProviders(value => value));
  $effect(() => { const refresh = props.refreshProviders; refresh(); });
  const missingProvider = $derived(state.provider.text !== '' && !availableProviders.some(provider => provider === state.provider.text));
  const paid = $derived(state.provider.text === 'deepseek-account' || state.provider.text === 'deepseek-official');
  const disabled = $derived(!state.writable || state.saving);
</script>
<ControlId bind:id={languageId} /><SettingsForm labels={formLabels(t)} {state} onSave={props.save} onDiscard={props.discard}><p class={css.notice}>{t('privacy')}</p><p class={css.notice}>{t(paid ? 'paidNotice' : 'anonymousNotice')}</p><div class={css.field}><div class={css.toolbar}><label for={providerId}>{t('provider')}</label>{#if state.provider.overridden}<Tag tone="neutral">{t('overridden')}</Tag><Button size="sm" {disabled} onClick={() => { props.resetField('provider'); }}>{t('reset')}</Button>{/if}</div><select id={providerId} value={state.provider.text} {disabled} aria-invalid={state.provider.invalid || undefined}
  onchange={(event) => { const value = event.target.value; event.target.value = state.provider.text; props.edit('provider', value); }}>{#if missingProvider}<option value={state.provider.text} disabled>{t('providerUnavailableOption', {
  provider: providerLabel(state.provider.text),
})}</option>{/if}{#each availableProviders as provider (provider)}<option value={provider}>{providerLabel(provider)}</option>{/each}</select>{#if state.provider.invalid}<p role="status">{t('invalidProvider')}</p>{/if}{#if missingProvider && !state.provider.invalid}<p role="status" class={css.notice}>{t('providerUnavailable')}</p>{/if}</div><SettingsValueField id={languageId} label={t('targetLanguage')} hint={t('targetLanguageHint')}
  {...state.targetLanguage} overriddenLabel={t('overridden')} resetLabel={t('reset')} invalidLabel={t('invalidLanguage')}
  {disabled} onEdit={(value) => { props.edit('targetLanguage', value); }} onReset={() => { props.resetField('targetLanguage'); }} /></SettingsForm>
