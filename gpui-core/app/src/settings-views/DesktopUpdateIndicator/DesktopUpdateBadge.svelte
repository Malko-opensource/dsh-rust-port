<script module>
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
import css from "../../ported/packages/client/ui-settings-general/src/client/DesktopUpdateIndicator.module.css";
import Tooltip from "../../primitives/Tooltip.svelte";
let { useDesktopUpdate, useConnectionState, t } = $props();
let { presentation: state, failed } = $derived(useDesktopUpdate(value => value));
let connection = $derived(useConnectionState(value => value));
let retryLabel = $derived(t('desktop.update.retry'));
let copy = $derived(state === undefined ? { label: retryLabel, detail: retryLabel } : updateCopy(state, t));
let label = $derived(failed ? retryLabel : copy.label);
</script>
{#if !(((connection === 'disconnected' || connection === 'connecting') && state?.phase !== 'installing')
        || (!failed && (state === undefined || (state.phase === 'idle' && state.configurationError === undefined))))}<Tooltip label={failed ? label : copy.detail} side={"right"}>{#snippet children(attach,anchorEvents)}<span role={"img"} aria-label={label} class={css.badge} use:attach {...anchorEvents({})}></span>{/snippet}</Tooltip>{/if}
