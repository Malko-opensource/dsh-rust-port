<script>
// Port of SharePermissionFields (SharePermissionFields.tsx): session permission, fork switch and per-plugin
// endpoint selection shared by the create form and the stored-share editor.
import Switch from '../../primitives/Switch.svelte';
import { SegmentedControl } from './primitives.js';
import ShareCapabilitiesPicker from './ShareCapabilitiesPicker.svelte';
import { sessionModeOptions } from '../../client-modules/packages/experimental/liveshare/src/client/share-options.js';
import css from '../../ported/packages/experimental/liveshare/src/client/ShareDialog.module.css';
let { sessionMode, modeUnsupported = false, allowsFork, offered, pluginAccess, capabilities, disabled,
  sessionModeControlId, capabilityControlId, onSessionMode, onAllowsFork, onPluginAccess, onCapabilities, t } = $props();
</script>
<div class={css.permissionSections}><div class={css.permissionBlock}><div class={css.row}><span class={css.rowLabel}>{t('dialog.sessionMode')}</span>{#if sessionMode === undefined}<span class={css.testWarn}>{t('dialog.permissions.modeUnsupported')}</span>{:else}<SegmentedControl id={sessionModeControlId} label={t('dialog.sessionMode')} value={sessionMode} {disabled} options={sessionModeOptions(t)} onChange={onSessionMode} />{/if}</div>{#if !(modeUnsupported || sessionMode === undefined)}<p class={css.hint}>{t(`dialog.sessionMode.hint.${sessionMode}`)}</p>{/if}<p class={css.warning} role="note">{t('dialog.ptcSandboxWarning')}</p></div><div class={css.permissionBlock}><div class={css.row}><span class={css.rowLabel}>{t('dialog.allowsFork')}</span><Switch checked={allowsFork} {disabled} label={t('dialog.allowsFork')} onChange={onAllowsFork} /></div><p class={css.hint}>{t('dialog.allowsForkHint')}</p></div><div class={css.permissionBlock}>{#if offered.length === 0}<p class={css.hint}>{t('dialog.capabilities.empty')}</p>{:else}<ShareCapabilitiesPicker {offered} access={pluginAccess} selection={capabilities} {disabled} controlId={capabilityControlId} onAccessChange={onPluginAccess} onChange={onCapabilities} {t} />{/if}</div></div>
