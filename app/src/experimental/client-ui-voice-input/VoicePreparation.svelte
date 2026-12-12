<!-- Port of VoicePreparation in client-ui-voice-input/src/client/PreparationCard.tsx: recognition preferences and
     preparation cards shared by plugin details and Settings. -->
<script>
  import css from '../../ported/packages/experimental/client-ui-voice-input/src/client/VoiceInput.module.css';
  import { offeredLanguages, providerLabel, selectedProvider } from '../../client-modules/packages/experimental/client-ui-voice-input/src/client/guidance.js';
  import MicrophonePicker from './MicrophonePicker.svelte';
  import PreparationCard from './PreparationCard.svelte';

  let { useSpeechReadiness, useAccountSignIn, signIn, ...props } = $props();
  const readiness = $derived(useSpeechReadiness(value => value)), catalog = $derived(readiness.catalog);
  const signInPresent = $derived(useAccountSignIn(present => present));
  let saving = $state(false), error = $state('');
  const configure = async (patch) => {
    saving = true; error = '';
    try { await props.configure(patch); } catch (failure) { error = failure instanceof Error ? failure.message : String(failure); }
    finally { saving = false; }
  };
  const selected = $derived(selectedProvider(catalog));
  const cloud = $derived(catalog?.providers.find(provider => provider.location === 'cloud'));
  // Automatic can pick the cloud provider, so its cost and guide show with Automatic as with an explicit cloud choice.
  const cloudBilled = $derived(cloud !== undefined && (catalog?.selection.mode === 'auto' || selected?.location === 'cloud'));
  // Key order is the menu order: automatic detection, the UI languages, then the remaining recognition languages.
  const languageNames = $derived({
    auto: props.t('auto'), zh: props.t('zh'), en: props.t('en'), ja: props.t('ja'), es: props.t('es'), fr: props.t('fr'), de: props.t('de'), ru: props.t('ru'), pt: props.t('pt'), yue: props.t('yue'), ko: props.t('ko'),
  });
  const language = $derived(catalog?.selection.language);
  const languages = $derived(offeredLanguages(catalog, Object.keys(languageNames)));
  const fallback = $derived(selected !== undefined && language !== undefined && !selected.languages.includes(language));
  // An explicit choice shows only its provider; Automatic lists cloud providers before Host-local ones.
  const cards = $derived(catalog === null ? []
    : catalog.selection.mode === 'explicit' ? catalog.providers.filter(provider => provider.id === catalog.selection.providerId)
      : [...catalog.providers].sort((a, b) => Number(a.location !== 'cloud') - Number(b.location !== 'cloud')));
</script>
<div>{#if catalog}<div class={css.preferences}><MicrophonePicker useMicrophoneDevice={props.useMicrophoneDevice} selectMicrophone={props.selectMicrophone} createRecording={props.createRecording} t={props.t} /><label>{props.t('provider')}<select value={catalog.selection.mode === 'auto' ? 'auto' : catalog.selection.providerId}
  disabled={!readiness.connected || saving}
  onchange={(event) => { const value = event.target.value; event.target.value = catalog.selection.mode === 'auto' ? 'auto' : catalog.selection.providerId; void configure({ providerId: value === 'auto' ? 'auto' : value }); }}><option value="auto">{props.t('providerAuto')}</option>{#each catalog.providers as provider (provider.id)}<option value={provider.id}>{providerLabel(provider, props.t)}</option>{/each}</select></label>{#if selected}<p class={css.selectionHint} role="status"><span>{props.t('selection.current', { name: providerLabel(selected, props.t) })}</span></p>{/if}{#if cloudBilled}<p class={css.billing}><span>{props.t('cloudBilling')}</span><a class={css.link} href={props.t('cloudGuideUrl')} target="_blank" rel="noopener noreferrer">{props.t('cloudGuide')}</a></p>{/if}<label>{props.t('language')}<select value={catalog.selection.language} disabled={!readiness.connected || saving}
  onchange={(event) => { const value = event.target.value; event.target.value = catalog.selection.language; void configure({ language: value }); }}>{#each languages as code (code)}<option value={code}>{languageNames[code] ?? code}</option>{/each}</select></label>{#if fallback}<p class={css.metric} role="status">{props.t(`languageFallback.${selected.location}`, { language: languageNames[catalog.selection.language] ?? catalog.selection.language })}</p>{/if}<p>{props.t(selected?.location === 'cloud' ? 'cloud' : 'local')}</p>{#if catalog.selection.mode === 'auto'}<p class={css.metric}>{props.t('selection.autoHelp')}</p>{/if}{#if error}<p role="alert">{props.t('failed', { message: error })}</p>{/if}</div>{/if}{#each cards as provider (provider.id)}<PreparationCard {provider} connected={readiness.connected}
  signIn={signInPresent ? signIn : undefined} prepare={props.prepare} cancelPreparation={props.cancelPreparation} t={props.t} />{/each}{#if !catalog}<p role="status">{props.t('loading')}</p>{/if}{#if readiness.error}<p role="alert">{props.t('failed', { message: readiness.error })}</p>{/if}</div>
