<script>
import {untrack} from "svelte";
const COPY_FEEDBACK_MS = 1_200;
import {primaryClick} from "../primitives/control-dom.js";
import css from "../ported/packages/experimental/client-ui-stats/src/client/stats.module.css";
let { clipboard, clipboardValue, t } = $props();
let status = $state.raw('idle');
function setStatus(next) { status = typeof next==="function" ? next(status) : next; }
let hookInput0 = $derived(status);
$effect(() => { void hookInput0; return untrack(() => {
        if (status === 'idle')
            return undefined;
        const timer = setTimeout(() => { setStatus('idle'); }, COPY_FEEDBACK_MS);
        return () => { clearTimeout(timer); };
    }); });
let label = $derived(status === 'copied'
        ? t('detail.copied')
        : status === 'failed' ? t('detail.copyFailed') : t('detail.copy'));
</script>
<button type={"button"} class={css.copy} title={t('detail.copy.title')} onclick={primaryClick(() => {
            try {
                void clipboard.writeText(clipboardValue).then(() => { setStatus('copied'); }, () => { setStatus('failed'); });
            }
            catch {
                setStatus('failed');
            }
        })}>{label}</button>
