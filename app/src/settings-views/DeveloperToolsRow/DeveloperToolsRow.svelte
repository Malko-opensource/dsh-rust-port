<script>
import css from "../../ported/packages/client/ui-settings-general/src/client/DeveloperToolsRow.module.css";
import Switch from "../../primitives/Switch.svelte";
let { useDeveloperTools, setEnabled, t } = $props();
let enabled = $derived(useDeveloperTools(value => value));
let busy = $state.raw(false);
function setBusy(next) { busy = typeof next === "function" ? next(busy) : next; }
let failed = $state.raw(false);
function setFailed(next) { failed = typeof next === "function" ? next(failed) : next; }
</script>
<div class={css.row}><div><div class={css.title}>{t('developerTools.title')}</div><div class={css.description}>{t('developerTools.description')}</div>{#snippet conditional0(left)}{#if left}<div role={"alert"}>{t('developerTools.error')}</div>{:else if typeof left==="number" || typeof left==="bigint"}{left}{/if}{/snippet}{@render conditional0(failed)}</div><Switch checked={enabled} disabled={busy} label={t('developerTools.title')} onChange={(next) => {
            setFailed(false);
            setBusy(true);
            void setEnabled(next).catch(() => { setFailed(true); }).finally(() => { setBusy(false); });
        }}></Switch></div>
