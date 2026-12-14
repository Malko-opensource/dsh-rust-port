<script>
// Port of PermissionPanel (packages/experimental/cua/src/client/PermissionPanel.tsx): native permission status and
// revocable application consent on the existing plugin page. Sub-views (Applications, PermissionDescription,
// PermissionAction, UnknownStatus, WindowsGuidance) are snippets; NoticeBox is the generator's projected component.
import css from '../../ported/packages/experimental/cua/src/client/PermissionPanel.module.css';
import Button from '../../primitives/Button.svelte';
import NoticeBox from '../../projected-ui/packages/experimental/cua/src/client/PermissionPanel/NoticeBox.svelte';
import { IconLayersOutlineRegular, IconSettingsOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
let props = $props();
const t = $derived(props.t);
const refresh = $derived(props.refresh);
const state = $derived(props.useCuaPermissions(value => value));
const observed = $derived(state.system.value);
const windows = $derived(observed?.platform === 'windows' || (observed === null && state.windowsProvider.value === true));
const apps = $derived(state.applications.value);
const transitioning = $derived(state.changing);
const busy = $derived(transitioning || state.system.busy);
const appsBusy = $derived(transitioning || state.applications.busy);
// A failed native query leaves the platform unknown until the Host inventory says whether a Windows provider is enabled.
const platformPending = $derived(observed === null && state.system.error !== null
  && state.windowsProvider.value === null && state.windowsProvider.error === null);
const loading = $derived(observed === null && (state.system.error === null || platformPending));
const mac = $derived(observed?.platform === 'darwin' ? observed : null);
const win = $derived(observed?.platform === 'windows' ? observed : null);
const application = $derived(state.system.error !== null ? undefined : mac?.launchApplication);
// An unidentified platform outranks the native query failure because the page cannot tell which guidance applies.
const providerError = $derived(observed === null ? state.windowsProvider.error : null);
const PERMISSIONS = ['accessibility', 'screenRecording'];
$effect(() => {
  const current = refresh;
  current();
  window.addEventListener('focus', current);
  return () => { window.removeEventListener('focus', current); };
});
const useKey = permission => permission === 'accessibility' ? 'accessibilityUse' : 'screenRecordingUse';
</script>
{#snippet retryAction(disabled)}<Button size="sm" variant="outline" {disabled} onClick={refresh}>{t('retry')}</Button>{/snippet}
{#snippet retryBusy()}{@render retryAction(busy)}{/snippet}
{#snippet description(app, permission, isLoading)}{#if app === undefined && !isLoading}<p>{t(useKey(permission))}</p>{:else}{@const parts = t(permission === 'accessibility' ? 'accessibilityPermission' : 'screenRecordingPermission').split('{application}')}<p>{parts[0]}<span class={css.applicationBadge}>{#if app === undefined}<span class={css.appPlaceholder}></span>{:else}{#if app.icon !== undefined}<img src={app.icon} alt="" width="20" height="20" draggable="false" />{/if}<span>{app.name}</span>{/if}</span>{parts[1]}</p>{/if}{/snippet}
{#snippet settingsContent(granted)}{t(granted === true ? 'granted' : 'unknown')}<IconSettingsOutlineRegular size={14} aria-hidden="true" />{/snippet}
{#snippet action(permission, granted)}{#if granted === false}<Button size="sm" variant="primary" className={css.permissionAction} disabled={busy} onClick={() => { props.request(permission); }}>{t('request')}</Button>{:else}<Button size="sm" variant="outline" className={css.permissionAction} disabled={busy} title={t('settings')} onClick={() => { props.openSettings(permission); }}>{@render settingsContent(granted)}</Button>{/if}{/snippet}
{#snippet unknownStatus(isLoading)}{#each PERMISSIONS as permission (permission)}<div class={css.permission} role="group" aria-label={t(useKey(permission))}>{#if isLoading}<div class={css.skeletonCopy} aria-hidden="true"><strong>{t(permission)}</strong>{@render description(undefined, permission, true)}</div>{:else}<div><strong>{t(useKey(permission))}</strong></div>{/if}{#if isLoading}<span class={css.buttonPlaceholder} aria-hidden="true"></span>{:else}<span>{t('unknown')}</span>{/if}</div>{/each}{/snippet}
{#snippet applications(title, list, icons, onAction, label, disabled)}<section class={css.group}><h4>{title}</h4><ul class={css.apps}>{#each list as app (app.id)}{@const iconPath = app.iconPath ?? app.executablePath}{@const icon = iconPath === undefined ? undefined : icons?.[iconPath]}<li><div class={css.application} title={app.executablePath}>{#if icon !== undefined}<img src={icon} alt="" width="32" height="32" draggable="false" />{:else}<span class={css.iconPlaceholder} aria-hidden="true"><IconLayersOutlineRegular size={24} /></span>{/if}<strong>{app.name}</strong></div><Button size="sm" variant="outline" {disabled} onClick={() => { onAction(app.id); }}>{label}</Button></li>{/each}</ul></section>{/snippet}
{#snippet windowsGuidance(system, error)}<div class={css.guidance} data-cua-guidance="true">{#if error !== null}<NoticeBox tone="danger" role="alert" title={t('windowsHelperFailed', { message: error })} body={t('queryFailedHint')} action={retryBusy} />{/if}{#if error === null && system !== null}{#if system.sessionLocked === true}<NoticeBox tone="danger" role="note" title={t('windowsLockedTitle')} body={t('windowsLockedBody')} />{/if}{#if system.sessionLocked === null}<NoticeBox tone="danger" role="note" title={t('windowsSessionUnknownTitle')} body={t('windowsSessionUnknown')} />{/if}{#if system.sessionLocked === false && !system.captureAvailable}<NoticeBox tone="warn" role="note" title={t('windowsCaptureUnavailableTitle')} body={t('windowsCaptureUnavailableNotice')} />{/if}{/if}<NoticeBox tone="warn" role="note" title={t('previewNoticeTitle')} body={t('previewNotice')} /><p>{t('windowsInstructions')}</p>{#if error === null && system !== null && !system.elevated}<p>{t('standardPrivileges')}</p>{/if}<p>{t('ptcRecommendation')}</p></div>{/snippet}
<div class={css.panels} data-cua-settings="true" aria-busy={String(transitioning || state.busy || loading)}>{#if windows}{@render windowsGuidance(win, state.system.error)}{:else}<section class={css.panel} aria-label={t('title')}><div class="{css.guidance} {css.panelGuidance}" data-cua-guidance="true"><NoticeBox tone="warn" role="note" title={t('previewNoticeTitle')} body={t('previewNotice')} /><p>{t('ptcRecommendation')}</p></div><h3>{t('title')}</h3>{#if state.system.error !== null && !platformPending}<NoticeBox tone="danger" role="alert" title={providerError === null ? t('queryFailed', { message: state.system.error }) : t('providerLookupFailed', { message: providerError })} body={t('queryFailedHint')} action={retryBusy} />{/if}{#if observed !== null || loading}<p class={observed === null ? css.pendingHint : undefined} aria-hidden={observed === null ? 'true' : undefined}>{t('permissionsIntro')}</p>{/if}<div class={css.card}>{#if mac === null}{@render unknownStatus(loading)}{:else}{#each PERMISSIONS as permission (permission)}<div class={css.permission} role="group" aria-label={t(permission)}><div><strong>{t(permission)}</strong>{@render description(application, permission, false)}</div>{@render action(permission, state.system.error !== null ? null : mac[permission])}</div>{/each}{/if}</div></section>{/if}<section class={css.panel} aria-label={t('applicationsTitle')}><h3>{t('applicationsTitle')}</h3><div class={css.card}>{#each ['applications', 'icons'] as key (key)}{#if state[key].error !== null}<div class={css.notice} role="alert"><span class={css.error}>{t(key === 'applications' ? 'applicationsFailed' : 'iconsFailed', { message: state[key].error })}</span>{@render retryAction(transitioning || state[key].busy)}</div>{/if}{/each}{#if apps === null}<p class={css.emptyState}><span class={css.appsPlaceholder} aria-hidden="true">{t('noApps')}</span></p>{:else}{#if apps.allowedApps.length === 0 && apps.blockedApps.length === 0}<p class={css.emptyState}>{t('noApps')}</p>{/if}{#if apps.allowedApps.length > 0}{@render applications(t('allowedApps'), apps.allowedApps, state.icons.value, props.revoke, t('revoke'), appsBusy || !apps.persistentAvailable)}{/if}{#if apps.blockedApps.length > 0}{@render applications(t('blockedApps'), apps.blockedApps, state.icons.value, props.retryApproval, t('retryApproval'), appsBusy)}{/if}{/if}</div></section></div>
