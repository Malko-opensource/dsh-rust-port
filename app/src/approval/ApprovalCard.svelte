<!-- Port of packages/client/ui-approval/src/client/ApprovalCard.tsx: the shared approval card; each caller keeps its
     decision policy and answer channel. The flow is reset for each request (React key={requestKey}). -->
<script>
import ApprovalFlow from './ApprovalFlow.svelte';
let props = $props();
</script>
{#key props.requestKey}<ApprovalFlow {...props} />{/key}
