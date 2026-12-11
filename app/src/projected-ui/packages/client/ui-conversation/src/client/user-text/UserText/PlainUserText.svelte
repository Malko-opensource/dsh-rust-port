<script>
import UserTextRun from "../../../../../ui-primitives/src/client/user-text/UserTextRun.svelte";
let { node } = $props();
</script>

<UserTextRun text={node.data.display ?? node.data.text}></UserTextRun>
