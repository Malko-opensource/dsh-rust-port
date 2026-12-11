<script>
import Toast from "../primitives/Toast.svelte";
let { useFailure, dismiss }=$props();

let failure = $derived(useFailure(value => value));
</script>
{#if failure === null}{:else}{#key failure.sequence}<Toast text={failure.text} onDone={dismiss}></Toast>{/key}{/if}
