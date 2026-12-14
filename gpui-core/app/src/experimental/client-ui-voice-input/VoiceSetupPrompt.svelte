<!-- Port of client-ui-voice-input/src/client/VoiceSetupPrompt.tsx: activation guidance after the Host inspects recognition
     readiness. Offers sign-in or navigation to installation without starting a download. -->
<script>
  import { voiceGuidance } from '../../client-modules/packages/experimental/client-ui-voice-input/src/client/guidance.js';
  import VoiceSetupDialog from './VoiceSetupDialog.svelte';
  let { useSpeechReadiness, useAccountSignIn, signIn, onDismiss, onOpenDetails, t } = $props();
  const readiness = $derived(useSpeechReadiness(value => value));
  const signInPresent = $derived(useAccountSignIn(present => present));
  const provider = $derived(readiness.catalog?.providers.find(item => item.id === readiness.catalog?.selection.providerId));
  const phase = $derived(readiness.connected ? provider?.preparation.phase : undefined);
  const guidance = $derived(voiceGuidance(readiness.catalog, readiness.connected));
  const prompt = $derived(guidance === 'unavailable' ? null : guidance);
  $effect(() => {
    if (phase !== undefined && phase !== 'checking' && prompt === null) onDismiss();
  });
</script>
<VoiceSetupDialog open={prompt !== null} kind={prompt ?? 'install'} {onDismiss} {onOpenDetails}
  onSignIn={signInPresent ? () => { onDismiss(); signIn(); } : undefined} {t} />
