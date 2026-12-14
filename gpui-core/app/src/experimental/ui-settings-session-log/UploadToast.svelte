<!-- Port of UploadToast from packages/client/ui-settings-session-log/src/client/UploadRow.tsx: the save outcome, kept in
     the shell after Settings closes; each outcome is a new toast (keyed by its sequence). -->
<script>
  import Toast from '../../primitives/Toast.svelte';

  let props = $props();
  const mutation = $derived(props.useMutation(value => value));
</script>

{#if mutation.notice !== null}{#key mutation.sequence}<Toast text={props.t(mutation.notice)} onDone={props.dismiss} tone={mutation.notice === 'saved' ? 'success' : undefined} />{/key}{/if}
