<!-- Port of TeamDisableConfirmation (packages/client/ui-agent-team/src/client/TeamDisableConfirmation.tsx @ 841f76d):
     the Session-targeted confirmation that outlives the model menu which opened it. Each request's Session keys one
     form, so a replacement request starts without the previous failure or pending state. -->
<script>
  import DisableConfirmationForm from './DisableConfirmationForm.svelte';

  let { useDisableRequest, cancelDisable, disableTeam, t } = $props();
  const request = $derived(useDisableRequest(value => value));
</script>
{#if request !== null}{#key request.sessionId}<DisableConfirmationForm sessionId={request.sessionId} {cancelDisable} {disableTeam} {t} />{/key}{/if}
