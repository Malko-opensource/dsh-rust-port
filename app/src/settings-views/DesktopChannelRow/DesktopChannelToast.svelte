<script>
import { IconWarningOutlineRegular } from "../../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import Toast from "../../primitives/Toast.svelte";
let { useChannel, dismiss, openConfiguration, t } = $props();
let notice = $derived(useChannel(value => value.notice));
</script>
{#if !(notice === undefined)}{#snippet propSnippet0()}<IconWarningOutlineRegular></IconWarningOutlineRegular>{/snippet}{#key notice.sequence}<Toast text={t(`desktop.channel.result.${notice.outcome}`)} {...notice.outcome === 'configuration' ? { holdMs: 10_000,
        actions: [{ label: t('desktop.channel.details'), onClick: openConfiguration }] } : {}} onDone={() => { dismiss(notice.sequence); }} {...(notice.outcome === 'applied' ? { tone: 'success' } : {icon: propSnippet0})}></Toast>{/key}{/if}
