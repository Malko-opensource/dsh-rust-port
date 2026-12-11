<script module>
function transitionText(from, to, unknown) {
    const field = from?.version !== to?.version ? 'version' : 'commit';
    return [from?.[field] ?? unknown, to?.[field] ?? unknown];
}
</script>
<script>
import clsx from "clsx";
import css from "../../ported/packages/client/ui-settings-general/src/client/HostReleasePrompt.module.css";
import Transition from "./Transition.svelte";
import Button from "../../primitives/Button.svelte";
import Modal from "../../primitives/Modal.svelte";
let { useReleaseChange, dismissRelease, reloadPage, t } = $props();
let change = $derived(useReleaseChange(value => value));
let unknown = $derived(t('hostRelease.unknown'));
let [serviceFrom, serviceTo] = $derived(transitionText(change.previous, change.host, unknown));
let [pageFrom, pageTo] = $derived(transitionText(change.page, change.host, unknown));
</script>
{#if !(change === undefined)}<Modal open={true} title={t('hostRelease.title')} description={t('hostRelease.description')} closeLabel={t('hostRelease.later')} onClose={dismissRelease} className={clsx(css.dialog)}>{#snippet footer()}<Button variant={"outline"} data-modal-autofocus={true} onClick={dismissRelease}>{t('hostRelease.later')}</Button><Button variant={"primary"} onClick={reloadPage}>{t('hostRelease.reload')}</Button>{/snippet}<div class={css.transitions}><Transition label={t('hostRelease.service')} from={serviceFrom} to={serviceTo} done={true}></Transition><Transition label={t('hostRelease.page')} from={pageFrom} to={pageTo} done={false}></Transition></div></Modal>{/if}
