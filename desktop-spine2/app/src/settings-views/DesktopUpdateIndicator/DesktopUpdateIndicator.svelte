<script module>
const BUSY_PHASES = new Set([
    'checking', 'downloading', 'verifying', 'installing',
]);
function updateCopy(state, t) {
    if (state.configurationError !== undefined)
        return { label: t('desktop.channel.unavailable'), detail: t(`desktop.update.configuration.${state.configurationError}`) };
    const labels = {
        idle: '',
        checking: t('desktop.update.checking'),
        available: t('desktop.update.available'),
        downloading: t('desktop.update.progress', { percent: state.percent ?? 0 }),
        verifying: t('desktop.update.verifying'),
        installing: t('desktop.update.installing'),
        ready: t('desktop.update.ready'),
        error: t('desktop.update.retry'),
    };
    const label = labels[state.phase];
    if (state.phase === 'checking' || state.phase === 'verifying' || state.phase === 'installing') {
        return { label, detail: state.version ?? label };
    }
    if (state.phase === 'error') {
        const failures = {
            configuration: t('desktop.update.configurationFailed'),
            check: t('desktop.update.checkFailed'),
            'check-network': t('desktop.update.checkNetworkFailed'),
            download: t('desktop.update.downloadFailed'),
            'download-space': t('desktop.update.downloadSpaceFailed'),
            'download-permission': t('desktop.update.downloadPermissionFailed'),
            'download-busy': t('desktop.update.downloadBusyFailed'),
            'download-network': t('desktop.update.downloadNetworkFailed'),
            install: t('desktop.update.installFailed'),
            'install-network': t('desktop.update.installNetworkFailed'),
            'stop-failed': t('desktop.update.stopFailed'),
            'tasks-changed': t('desktop.update.tasksChanged'),
            'tasks-unavailable': t('desktop.update.tasksUnavailable'),
            'fullscreen-timeout': t('desktop.update.fullscreenTimeout'),
        };
        return { label, detail: failures[state.failure ?? 'install'] };
    }
    if (state.phase === 'downloading' && state.version !== undefined) {
        return { label, detail: t('desktop.update.downloadDetail', { percent: state.percent ?? 0, version: state.version }) };
    }
    return { label, detail: state.version === undefined
            ? label
            : t('desktop.update.versionDetail', { label, version: state.version }) };
}
</script>
<script>
import { IconDownloadOutlineRegular } from "../../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import { IconLoadingOutlineRegular } from "../../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import css from "../../ported/packages/client/ui-settings-general/src/client/DesktopUpdateIndicator.module.css";
import Tooltip from "../../primitives/Tooltip.svelte";
let { wide, hidden, t, view, onOpen } = $props();
let { presentation: state, failed, opening } = $derived(view);
let retryLabel = $derived(t('desktop.update.retry'));
let copy = $derived(state === undefined ? { label: retryLabel, detail: retryLabel } : updateCopy(state, t));
let label = $derived(failed ? retryLabel : copy.label);
let error = $derived(failed || state?.phase === 'error' || state?.configurationError !== undefined);
let busy = $derived(opening || (state !== undefined && state.configurationError === undefined && BUSY_PHASES.has(state.phase)));
let disabled = $derived(opening || (busy && state?.phase !== 'downloading'));
</script>
{#if !(!wide || hidden || (!failed && (state === undefined || (state.phase === 'idle' && state.configurationError === undefined))))}<Tooltip label={failed ? retryLabel : copy.detail} side={"top"}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.indicator} aria-label={label} aria-disabled={disabled} use:attach {...anchorEvents({onclick:() => { if (!disabled)
        onOpen(); }})}><span class={css.icon} aria-hidden={"true"}>{#if error}<span class={css.errorDot}></span>{:else}{#if busy}<IconLoadingOutlineRegular className={css.spinner} size={14}></IconLoadingOutlineRegular>{:else}<IconDownloadOutlineRegular size={14}></IconDownloadOutlineRegular>{/if}{/if}</span><span class={!error && state?.phase === 'downloading' ? css.progress : undefined}>{label}</span></button>{/snippet}</Tooltip>{/if}
