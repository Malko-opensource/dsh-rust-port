<script module>
const UNLOCK_CLICKS_REQUIRED = 5;
</script>
<script>
import css from "../../ported/packages/client/ui-settings-general/src/client/CurrentVersionRow.module.css";
import Button from "../../primitives/Button.svelte";
import Modal from "../../primitives/Modal.svelte";
let { t, useChannel, unlock } = $props();
let snapshot = $derived(useChannel(value => value));
let clicks = $state.raw(0);
function setClicks(next) { clicks = typeof next === "function" ? next(clicks) : next; }
let confirming = $state.raw(false);
function setConfirming(next) { confirming = typeof next === "function" ? next(confirming) : next; }
let version = $derived("0.2.3-alpha.3");
let state = $derived(snapshot.state);
let canUnlock = $derived(unlock !== undefined
        && state !== undefined
        && !state.unlocked
        && !state.changing
        && state.error === undefined
        && snapshot.pending === undefined
        && !snapshot.failed);
let dismiss = $derived(() => { setConfirming(false); });
</script>
{#if !(version === undefined)}<div class={css.row} onclick={canUnlock ? () => {
            const next = clicks + 1;
            if (next >= UNLOCK_CLICKS_REQUIRED) {
                setClicks(0);
                setConfirming(true);
            }
            else {
                setClicks(next);
            }
        } : undefined}>{t('general.currentVersion', { version })}</div>{#snippet conditional0(left)}{#if left}<Modal open={confirming} tone={"warning"} title={t('desktop.channel.unlock.title')} description={t('desktop.channel.unlock.description')} closeLabel={t('close')} onClose={dismiss} backdropBlur={false}>{#snippet footer()}<Button variant={"outline"} data-modal-autofocus={true} onClick={dismiss}>{t('desktop.channel.unlock.cancel')}</Button><Button variant={"primary"} onClick={() => {
                    setConfirming(false);
                    void unlock();
                }}>{t('desktop.channel.unlock.confirm')}</Button>{/snippet}</Modal>{:else if typeof left==="number" || typeof left==="bigint"}{left}{/if}{/snippet}{@render conditional0(canUnlock)}{/if}
