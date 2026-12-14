<!-- Port of client-ui-read-aloud/src/client/ReadAloudSettings.tsx: bundle details — the voice preference with its
     audition, what keeps the control hidden, how reading is billed, which languages are read, and the guide link. -->
<script>
  import Button from '../../primitives/Button.svelte';
  import Toast from '../../primitives/Toast.svelte';
  import { IconWarningOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-read-aloud/src/client/ReadAloud.module.css';
  import ReadControl from './ReadControl.svelte';
  let { useReadAloudStatus, useReader, useAccountSignIn, signIn, configure, toggleSample, stopSample, dismissSampleNotice, t } = $props();
  /** Display names of the voices this Client knows; another id is shown as written. */
  const VOICE_NAMES = new Map([['stella', 'voice.stella'], ['tide', 'voice.tide']]);
  /** Audition failures that a sign-in, another API key, or a restored balance resolves; any other is a service failure. */
  const CREDENTIAL = new Set(['sign-in-required', 'api-key-invalid', 'quota-exceeded']);
  /** A failure names what to check, so it stays longer than the default three seconds. */
  const HOLD_MS = 6000;
  const state = $derived(useReadAloudStatus(status => status.state));
  const synthesis = $derived(useReadAloudStatus(status => status.synthesis));
  const phase = $derived(useReader(reader => reader.sample?.phase));
  const notice = $derived(useReader(reader => reader.sampleNotice));
  const canSignIn = $derived(useAccountSignIn(present => present));
  let saving = $state(false);
  let unsaved = $state(false);
  const field = $props.id();
  // Leaving the details ends the audition: no control for it remains on screen.
  $effect(() => stopSample);
  const choose = async (voice) => {
    saving = true;
    unsaved = false;
    try {
      await configure(voice);
    } catch (_refused) {
      // The Host kept the earlier voice and the status stream still reports it; the line below says so.
      unsaved = true;
    } finally {
      saving = false;
    }
  };
</script>
{#snippet icon()}<IconWarningOutlineRegular />{/snippet}
<div class={css.settings}>{#if state === 'sign-in-required'}<p class={css.status} role="status"><span>{t('settings.signInRequired')}</span>{#if canSignIn}<Button size="sm" onClick={signIn}>{t('settings.signIn')}</Button>{/if}</p>{/if}{#if state === 'unavailable'}<p class={css.status} role="status">{t('settings.unavailable')}</p>{/if}{#if synthesis !== undefined}<div class={css.voice}><label for={field}>{t('settings.voice')}</label><select id={field} value={synthesis.voice} disabled={saving} onchange={(event) => { const voice = event.target.value; event.target.value = synthesis.voice; void choose(voice); }}>{#each synthesis.voices as voice (voice)}<option value={voice}>{VOICE_NAMES.get(voice) === undefined ? voice : t(VOICE_NAMES.get(voice))}</option>{/each}</select><ReadControl {phase} idleLabel={t('settings.sample')} busyLabel={t('settings.sampleStop')} disabled={state !== 'ready'}
  onToggle={() => { toggleSample({ voice: synthesis.voice, language: t('settings.sampleLanguage'), sampleRate: synthesis.sampleRate }); }} />{#if unsaved}<p class={css.voiceError} role="alert">{t('settings.voiceFailed')}</p>{/if}</div>{/if}<p class={css.billing}><span>{t('settings.billing')}</span><span>{t('settings.languages')}</span><a class={css.link} href={t('settings.guideUrl')} target="_blank" rel="noopener noreferrer">{t('settings.guide')}</a></p>{#if notice !== null}{#key notice.seq}<Toast text={t(CREDENTIAL.has(notice.kind) ? 'sample.credential' : 'sample.unavailable')} {icon} holdMs={HOLD_MS}
  onDone={() => { dismissSampleNotice(notice.seq); }} />{/key}{/if}</div>
