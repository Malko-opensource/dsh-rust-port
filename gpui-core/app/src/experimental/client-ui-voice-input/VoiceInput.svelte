<!-- Port of client-ui-voice-input/src/client/VoiceInput.tsx: click-to-record toolbar activity; transcripts remain in the
     original Session draft. Renders a compact microphone or an expanded capture, transcription, or retry row. -->
<script>
  import { untrack } from 'svelte';
  import Button from '../../primitives/Button.svelte';
  import StateDot from '../../primitives/StateDot.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { IconCloseOutlineRegular, IconMicrophoneOutlineRegular, IconStopFillRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { audioBase64 } from '../../ported/packages/experimental/client-ui-voice-input/src/client/audio.ts';
  import css from '../../ported/packages/experimental/client-ui-voice-input/src/client/VoiceInput.module.css';
  import { failureText } from '../../client-modules/packages/experimental/client-ui-voice-input/src/client/failure-text.js';
  import { canRecord, localProvider, selectedProvider, voiceGuidance } from '../../client-modules/packages/experimental/client-ui-voice-input/src/client/guidance.js';
  import Waveform from './Waveform.svelte';
  import VoiceSetupDialog from './VoiceSetupDialog.svelte';

  let { sessionId, inputActions, locked, onActiveChange, createRecording, transcribe, openSettings, configure, signIn,
    useSpeechReadiness, usePluginNavigation, useAccountSignIn, t } = $props();

  async function disposeRecording(capture) {
    try { await capture.dispose(); } catch (_error) {
      // Tracks stop before AudioContext.close(); a close failure must not hide the recording result.
    }
  }

  const readiness = $derived(useSpeechReadiness(value => value));
  const catalog = $derived(readiness.catalog);
  const navigable = $derived(usePluginNavigation(present => present));
  const signInPresent = $derived(useAccountSignIn(present => present));
  const provider = $derived(selectedProvider(catalog)), local = $derived(localProvider(catalog));
  // A provider switch blocks recording until the catalog shows the new selection, so no recording reaches the old one.
  let switching = $state(undefined);
  $effect(() => {
    if (switching !== undefined && catalog?.selection.providerId === switching) switching = undefined;
  });
  const usable = $derived(readiness.connected && canRecord(provider) && switching === undefined);
  const cloud = $derived(provider?.location === 'cloud');
  let phase = $state('idle'), message = $state(''), pending = $state('');
  let action = $state.raw(undefined);
  let setupOpen = $state(false);
  $effect(() => { if (usable) untrack(() => { setupOpen = false; }); });
  // Read by the template like React's render-time ref reads; the phase change accompanying each assignment re-renders.
  let current = $state.raw(undefined), generation = 0;
  const expanded = $derived(phase !== 'idle');
  $effect.pre(() => {
    const value = expanded, notify = onActiveChange;
    untrack(() => notify(value));
    return () => { untrack(() => notify(false)); };
  });

  const cancel = () => {
    generation++;
    const active = current;
    current = undefined;
    if (active) { clearTimeout(active.timer); active.abort.abort(); void disposeRecording(active.capture); }
    pending = ''; message = ''; action = undefined; phase = 'idle'; setupOpen = false;
  };
  $effect(() => {
    sessionId;
    untrack(() => { pending = ''; message = ''; action = undefined; phase = 'idle'; setupOpen = false; });
    const blur = () => { if (current?.phase === 'recording') cancel(); };
    const visibility = () => {
      if (document.hidden && current && current.phase !== 'transcribing') cancel();
    };
    const escape = (event) => {
      if (event.key === 'Escape' && current) { event.preventDefault(); cancel(); }
    };
    window.addEventListener('blur', blur); document.addEventListener('visibilitychange', visibility);
    document.addEventListener('keydown', escape);
    return () => {
      window.removeEventListener('blur', blur); document.removeEventListener('visibilitychange', visibility);
      document.removeEventListener('keydown', escape);
      generation++;
      const active = untrack(() => current);
      current = undefined;
      if (active) { clearTimeout(active.timer); active.abort.abort(); void disposeRecording(active.capture); }
    };
  });

  const feedback = (text, recovery) => { message = text; action = recovery; phase = 'feedback'; };
  const finish = async () => {
    const active = current;
    if (!active || active.phase !== 'recording') return;
    active.phase = 'transcribing';
    const run = generation;
    clearTimeout(active.timer); phase = 'transcribing';
    try {
      const audio = await active.capture.stop(active.maxDurationSeconds);
      if (run !== generation) return;
      if (audio.byteLength > active.maxAudioBytes) { feedback(t('tooLarge')); return; }
      const result = await transcribe({ audioBase64: audioBase64(audio), providerId: active.selection.providerId,
        language: active.selection.language }, active.abort.signal);
      if (run !== generation) return;
      if (!result.ok) {
        const code = result.error.code === 'speech/transcription-failed' ? result.error.details.code : undefined;
        if (code === undefined) { feedback(t('failed', { message: result.error.message })); return; }
        feedback(t(`failure.${code}`), code === 'sign-in-required' && signInPresent ? { kind: 'sign-in' }
          : (code === 'service-unavailable' || code === 'quota-exceeded') && local !== undefined
            ? { kind: 'use-local', provider: local } : undefined);
        return;
      }
      if (result.value.text === '') { feedback(t('empty')); return; }
      if (!inputActions.insertText(result.value.text, active.span)) { pending = result.value.text; feedback(t('conflict')); return; }
      phase = 'idle';
    } catch (failure) {
      await disposeRecording(active.capture);
      if (run === generation) feedback(failureText(failure, t));
    } finally { if (run === generation) current = undefined; }
  };
  const start = async () => {
    if (!catalog || !usable || locked || current) return;
    const run = ++generation;
    const active = { capture: createRecording(), abort: new AbortController(),
      span: inputActions.captureInsertion(), selection: catalog.selection, cloud,
      maxDurationSeconds: catalog.maxDurationSeconds, maxAudioBytes: catalog.maxAudioBytes, phase: 'requesting' };
    current = active;
    message = ''; pending = ''; action = undefined; phase = 'requesting';
    try {
      await active.capture.start((failure) => {
        if (run !== generation || current !== active || active.phase === 'transcribing') return;
        current = undefined;
        clearTimeout(active.timer); active.abort.abort();
        feedback(failureText(failure, t));
      });
      if (run !== generation || current !== active) return;
      active.phase = 'recording';
      phase = 'recording';
      active.timer = setTimeout(() => { void finish(); }, active.maxDurationSeconds * 1000);
    } catch (failure) {
      await disposeRecording(active.capture);
      if (run === generation) { current = undefined; feedback(failureText(failure, t)); }
    }
  };
  const guidance = $derived(voiceGuidance(catalog, readiness.connected));
  const useLocal = (target) => {
    setupOpen = false; action = undefined; phase = 'idle'; switching = target.id;
    void configure({ providerId: target.id }).then(() => {
      if (target.preparation.phase === 'unprepared' && navigable) openSettings();
    }, (failure) => { switching = undefined; feedback(failureText(failure, t)); });
  };
  const requestSignIn = () => { setupOpen = false; action = undefined; phase = 'idle'; signIn(); };
</script>
{#if !expanded}<Tooltip label={t(cloud ? 'dictateCloud' : 'dictate')} disabled={!usable} side="top" portal>{#snippet children(attach, events)}<span class={css.triggerAnchor} use:attach {...events({})}><Button className={css.trigger} size="sm" disabled={locked}
  aria-label={t(usable ? 'start' : 'setupPrompt.trigger')} aria-haspopup={usable ? undefined : 'dialog'}
  onMouseDown={(event) => { event.preventDefault(); }}
  onClick={() => { if (usable) void start(); else setupOpen = true; }}><IconMicrophoneOutlineRegular size={18} /></Button></span>{/snippet}</Tooltip><VoiceSetupDialog open={setupOpen && guidance !== null} kind={guidance ?? 'unavailable'}
  onDismiss={() => { setupOpen = false; }}
  onOpenDetails={navigable ? () => { setupOpen = false; openSettings(); } : undefined}
  onSignIn={signInPresent ? requestSignIn : undefined} onUseLocal={local === undefined ? undefined : () => { useLocal(local); }} {t} />{:else}<div class={css.captureRow} data-voice-activity={phase}><Button type="button" className={css.roundButton} size="sm" aria-label={t(pending ? 'discard' : 'cancel')}
  onClick={cancel}><IconCloseOutlineRegular size={14} /></Button>{#if phase === 'recording'}<Waveform recording={current?.capture} label={t('recording')} />{:else}<span class={css.activityMessage} role="status" title={pending || message}>{#if phase === 'requesting' || phase === 'transcribing'}<StateDot state="ongoing" />{/if}{phase === 'feedback' ? message : t(phase === 'requesting' ? 'requesting'
  : provider?.preparation.phase === 'waking' ? 'wakingShort' : current?.cloud === true ? 'transcribingCloud' : 'transcribingShort')}</span>{/if}{#if phase === 'recording'}<Button type="button" className={css.roundButton} size="sm" aria-label={t('stop')}
  onClick={() => { void finish(); }}><IconStopFillRegular size={14} /></Button>{/if}{#if phase === 'feedback' && action !== undefined}<Button className={css.inlineAction} size="sm" type="button"
  onClick={action.kind === 'sign-in' ? requestSignIn : () => { useLocal(action.provider); }}>{t(action.kind === 'sign-in' ? 'signIn' : 'useLocal')}</Button>{/if}{#if phase === 'feedback'}{#if pending}<Button className={css.inlineAction} size="sm" type="button" onClick={() => {
    if (inputActions.insertText(pending, inputActions.captureInsertion())) { pending = ''; phase = 'idle'; }
  }}>{t('insert')}</Button>{:else}<Button className={css.roundButton} size="sm" type="button" aria-label={t('retryRecording')} disabled={!usable || locked}
  onClick={() => { void start(); }}><IconMicrophoneOutlineRegular size={18} /></Button>{/if}{/if}</div>{/if}
