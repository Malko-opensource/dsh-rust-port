<script module>
const RECOVERY_CONFIRMATION_MS = 2_000;
const CONNECTING_MIN_VISIBLE_MS = 800;
</script>
<script>
import clsx from "clsx";
import css from "../../ported/packages/client/ui-settings-general/src/client/SettingsRoot.module.css";
import {popupRef} from "../../primitives/popup-dom.svelte.js";
import {untrack} from "svelte";
import ForwardSlot from "../../ForwardSlot.svelte";
import Tooltip from "../../primitives/Tooltip.svelte";
import ConnectionIndicator from "../../primitives/ConnectionIndicator.svelte";
import {DesktopUpdateIndicator} from "../DesktopUpdateIndicator/index.js";
import SettingsPanel from "./SettingsPanel.svelte";
import {primaryClick} from "../../primitives/control-dom.js";
let { wide, reconnect, useConnectionState, useSections, useOnboardingSteps, useSessions, renderSlot, renderFactorySlot, t, useDesktopUpdate, openDesktopUpdate, useStore, actions, useShortcuts, useDocumentPortal, } = $props();
let Portal = $derived(useDocumentPortal());
let { open, activeId } = $derived(useStore(state => state));
let shortcut = $derived(useShortcuts(rows => rows.find(row => row.id === 'settings.open')));
let { close, openSection } = $derived(actions);
let requestedOnboarding = $state.raw(undefined);
function setRequestedOnboarding(next) { requestedOnboarding = typeof next==="function" ? next(requestedOnboarding) : next; }
let completedOnboarding = $state.raw((() => new Set())());
function setCompletedOnboarding(next) { completedOnboarding = typeof next==="function" ? next(completedOnboarding) : next; }
let showRecovery = $state.raw(false);
function setShowRecovery(next) { showRecovery = typeof next==="function" ? next(showRecovery) : next; }
let holdConnecting = $state.raw(false);
function setHoldConnecting(next) { holdConnecting = typeof next==="function" ? next(holdConnecting) : next; }
const connectingShownAt = popupRef(undefined);
let rows = $derived(useSections(s => s));
let desktopUpdate = $derived(useDesktopUpdate(state => state));
let connectionState = $derived(useConnectionState(state => state));
const previousConnectionState = popupRef(connectionState);
let onboardingSteps = $derived(useOnboardingSteps(s => s));
let onboardingActive = $derived(useSessions((state) => {
        const main = Object.values(state.byId)
            .find(session => (session.retainedBy.mainView ?? 0) > 0);
        return state.phase === 'ready' && (main === undefined || main.blank);
    }));
let onboardingStep = $derived(requestedOnboarding !== undefined
        ? onboardingSteps.find(step => step.id === requestedOnboarding)
        : onboardingActive
            ? onboardingSteps.find(step => !completedOnboarding.has(step.id))
            : undefined);
let hookInput0 = $derived(onboardingActive);
$effect(() => { void hookInput0; return untrack(() => {
        if (onboardingActive)
            return;
        setCompletedOnboarding(new Set());
    }); });
const onboardingStepSeen = popupRef(onboardingStep);
let hookInput1 = $derived(onboardingStep);
let hookInput2 = $derived(open);
let hookInput3 = $derived(close);
$effect(() => { void hookInput1; void hookInput2; void hookInput3; return untrack(() => {
        const appeared = onboardingStepSeen.current === undefined && onboardingStep !== undefined;
        onboardingStepSeen.current = onboardingStep;
        if (appeared && open)
            close();
    }); });
let hookInput4 = $derived(connectionState);
$effect(() => { void hookInput4; return untrack(() => {
        const previous = previousConnectionState.current;
        previousConnectionState.current = connectionState;
        if (connectionState !== 'connected') {
            setShowRecovery(false);
            return;
        }
        if (previous !== 'disconnected' && previous !== 'connecting')
            return;
        setShowRecovery(true);
    }); });
let hookInput5 = $derived(showRecovery);
let hookInput6 = $derived(holdConnecting);
$effect(() => { void hookInput5; void hookInput6; return untrack(() => {
        if (!showRecovery || holdConnecting)
            return;
        const timeout = window.setTimeout(() => { setShowRecovery(false); }, RECOVERY_CONFIRMATION_MS);
        return () => { window.clearTimeout(timeout); };
    }); });
let hookInput7 = $derived(connectionState);
$effect(() => { void hookInput7; return untrack(() => {
        if (connectionState === 'connecting') {
            connectingShownAt.current = Date.now();
            return;
        }
        const shownAt = connectingShownAt.current;
        if (shownAt === undefined)
            return;
        connectingShownAt.current = undefined;
        const remaining = CONNECTING_MIN_VISIBLE_MS - (Date.now() - shownAt);
        if (remaining <= 0)
            return;
        setHoldConnecting(true);
        const timeout = window.setTimeout(() => { setHoldConnecting(false); }, remaining);
        return () => {
            window.clearTimeout(timeout);
            setHoldConnecting(false);
        };
    }); });
const completeOnboardingStep = (id) => {
        setRequestedOnboarding(undefined);
        setCompletedOnboarding((previous) => {
            if (previous.has(id))
                return previous;
            return new Set([...previous, id]);
        });
    };
let connectionIndicator = $derived.by(() => { let connectionIndicator;
if (connectionState === 'connecting' || holdConnecting) {
        connectionIndicator = 'connecting';
    }
    else if (connectionState === 'disconnected') {
        connectionIndicator = 'disconnected';
    }
    else if (showRecovery) {
        connectionIndicator = 'recovered';
    }
return connectionIndicator; });
const openSettings = (sectionId) => {
        if (sectionId === undefined)
            actions.open();
        else
            actions.openSection(sectionId);
    };
</script>
<div class={css.noticeRow} hidden={!wide}><div class={css.notice}><ForwardSlot request={renderSlot('settings.notice', { openSettings })} /></div></div><div class={clsx(css.triggerRow, !wide && css.railRow)}><ForwardSlot request={renderSlot('settings.launcher', {
            wide, settingsOpen: open, openSettings,
            ...(shortcut?.keys.length ? { settingsShortcut: { keys: shortcut.keys, aria: shortcut.aria } } : {}),
            openOnboarding: (id) => { close(); setRequestedOnboarding(id); },
        })}>{#snippet fallback()}<Tooltip disabled={open} label={t('trigger')} shortcutKeys={shortcut?.keys}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={clsx(css.trigger, !wide && css.rail)} aria-label={t('trigger')} aria-keyshortcuts={shortcut?.aria} aria-haspopup={"dialog"} aria-expanded={open} use:attach {...anchorEvents({"onclick": primaryClick(() => { actions.open(); })})}><ForwardSlot request={renderSlot('settings.trigger', { wide })} /></button>{/snippet}</Tooltip>{/snippet}</ForwardSlot><ConnectionIndicator state={wide && desktopUpdate.presentation?.phase !== 'installing' ? connectionIndicator : undefined} disconnectedLabel={t('connection.error')} connectingLabel={t('connection.connecting')} recoveredLabel={t('connection.connected')} reconnectActionLabel={t('connection.reconnect')} restartActionLabel={t('connection.restart')} onReconnect={reconnect}></ConnectionIndicator><DesktopUpdateIndicator wide={wide} hidden={connectionIndicator !== undefined && desktopUpdate.presentation?.phase !== 'installing'} t={t} view={desktopUpdate} onOpen={openDesktopUpdate}></DesktopUpdateIndicator></div>{#if open}<Portal><SettingsPanel rows={rows} renderSlot={renderSlot} renderFactorySlot={renderFactorySlot} activeId={activeId} onSelect={actions.select} onClose={close}></SettingsPanel></Portal>{/if}{#if onboardingStep !== undefined}<ForwardSlot request={renderSlot('settings.onboarding', {
            stepId: onboardingStep.id,
            explicit: requestedOnboarding !== undefined,
            complete: () => { completeOnboardingStep(onboardingStep.id); },
            openSection,
        }, {only: onboardingStep.id})} />{/if}
