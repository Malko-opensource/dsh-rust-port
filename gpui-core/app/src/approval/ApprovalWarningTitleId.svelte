<script>
// The second id of ApprovalWarning. The original allocates both ids at the persistent owner
// (ApprovalWarning.tsx:23-24, two useId calls), so the title id survives closing and reopening the risk details. A
// Svelte component has one $props.id(), so ApprovalWarning renders this unconditionally and binds the result out.
// Renders nothing.
let { id = $bindable() } = $props();
const own = $props.id();
id = own;
</script>
