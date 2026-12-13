<script>
// Port of SidechatToast (views.tsx): the last creation failure as a root Toast, restarted per notice serial.
import Toast from '../../primitives/Toast.svelte';
let { useNotice, dismiss, t } = $props();
const notice = $derived(useNotice(value => value));
</script>
{#if notice !== null}{#key notice.serial}<Toast text={t(notice.key)} onDone={dismiss} />{/key}{/if}
