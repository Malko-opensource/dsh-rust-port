<!-- Port of client-ui-voice-input/src/client/VoiceSetupDialog.tsx: shared modal for voice activation and unavailable
     recognition. Guides activation or microphone clicks to sign-in or the plugin details; never starts preparation. -->
<script>
  import Button from '../../primitives/Button.svelte';
  import Modal from '../../primitives/Modal.svelte';
  let { open, kind, onDismiss, onOpenDetails, onSignIn, onUseLocal, t } = $props();
  const TITLE = { install: 'setupPrompt.title', 'install-or-sign-in': 'choicePrompt.title', 'sign-in': 'signInPrompt.title', unavailable: 'setupPrompt.unavailableTitle' };
  const BODY = { install: 'setupPrompt.body', 'install-or-sign-in': 'choicePrompt.body', 'sign-in': 'signInPrompt.body', unavailable: 'setupPrompt.unavailableBody' };
  const offersSignIn = $derived(kind === 'sign-in' || kind === 'install-or-sign-in');
  const signIn = $derived(offersSignIn && onSignIn !== undefined);
  const details = $derived(onOpenDetails !== undefined && kind !== 'sign-in');
</script>
{#snippet footer()}{#if kind === 'sign-in' && onUseLocal !== undefined}<Button variant="ghost" onClick={onUseLocal}>{t('useLocal')}</Button>{:else}<Button variant="ghost" onClick={onDismiss}>{t('setupPrompt.later')}</Button>{/if}{#if details}<Button variant={signIn ? 'outline' : 'primary'} data-modal-autofocus={signIn ? undefined : "true"} onClick={onOpenDetails}>{t(kind === 'install' ? 'setupPrompt.open' : kind === 'install-or-sign-in' ? 'choicePrompt.download' : 'setupPrompt.details')}</Button>{/if}{#if signIn}<Button variant="primary" data-modal-autofocus="true" onClick={onSignIn}>{t('signIn')}</Button>{/if}{/snippet}
<Modal {open} title={t(TITLE[kind])} closeLabel={t('cancel')} onClose={onDismiss} description={t(BODY[kind])} {footer} />
