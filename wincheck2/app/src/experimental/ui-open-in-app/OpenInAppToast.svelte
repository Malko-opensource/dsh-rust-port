<!-- Port of OpenInAppToast (open-toast.tsx): a mobile handoff confirmation or a native-open failure. -->
<script>
  import Toast from '../../primitives/Toast.svelte';
  import { IconWarningOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';

  let props = $props();
  const toast = $derived(props.useToast(current => current));
</script>

{#snippet warning()}<IconWarningOutlineRegular />{/snippet}
{#if toast !== null}{#key toast.seq}{#if toast.kind === 'failed'}<Toast text={props.t(toast.failure === 'revealError' ? 'path.revealError' : 'path.openError')} icon={warning} onDone={props.dismiss} />{:else}<Toast text={props.t(toast.kind === 'opened' ? 'path.opened' : 'path.revealed')} tone="success" onDone={props.dismiss} />{/if}{/key}{/if}
