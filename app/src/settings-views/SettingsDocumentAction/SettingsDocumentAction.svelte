<script>
import css from "../../ported/packages/client/ui-settings-general/src/client/SettingsDocumentAction.module.css";
import Button from "../../primitives/Button.svelte";
import {untrack} from "svelte";
let { controller, useSnapshot, t } = $props();
let state = $derived(useSnapshot(snapshot => snapshot));
$effect(() => { controller; return untrack(() => {
        void controller.load();
    }); });
</script>
{#if !(state.status !== 'ready')}<div class={css.action}>{#if state.error === null}{:else}<span class={css.error} role={"alert"}>{t('openDocument.error')}</span>{/if}<Button variant={"outline"} size={"sm"} disabled={state.opening} onClick={() => { void controller.open(); }}>{t('openDocument')}</Button></div>{/if}
