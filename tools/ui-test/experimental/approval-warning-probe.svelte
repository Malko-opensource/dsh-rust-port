<!-- Render scene of the ApprovalWarning spec cases (ui-approval.client.spec.tsx:586-730): the warning between optional
     focus neighbours, and optionally a foreground Modal rendered after it. -->
<script>
  import ApprovalWarning from '../../../app/src/approval/ApprovalWarning.svelte';
  import Modal from '../../../app/src/primitives/Modal.svelte';
  let { warning, Portal, before = false, after = false, outside = false, modal = false, onClose = () => {} } = $props();
</script>
{#if before}<button>Before</button>{/if}<ApprovalWarning {warning} {Portal} />{#if after}<button>After</button>{/if}{#if outside}<button>Outside</button>{/if}{#if modal}<Modal open title="Foreground" closeLabel="Close modal" {onClose} />{/if}
