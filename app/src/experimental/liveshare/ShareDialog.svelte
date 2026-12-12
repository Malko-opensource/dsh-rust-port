<script>
// Port of LiveshareShareDialog (ShareDialog.tsx): the owner's share dialog for one Session — Relay address,
// sign-in, create form or the existing share's link and permission editor. Hooks become state factories:
// shareRelayAddress, ownerIdentityLogin, shareEdit and shareCreateForm (*.svelte.js in this folder).
import { untrack } from 'svelte';
import Button from '../../primitives/Button.svelte';
import Input from '../../primitives/Input.svelte';
import Modal from '../../primitives/Modal.svelte';
import Tooltip from '../../primitives/Tooltip.svelte';
import { IconCloseOutlineRegular, IconQuestionOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import { writeClipboard } from '../../ported/packages/client/ui-primitives/src/client/clipboard.ts';
import { mirrorValue } from './shared.js';
import { mayCreateShare } from '../../ported/packages/experimental/liveshare/src/client/owner-identity.ts';
import { ownerIdentityLogin } from './owner-identity-login.svelte.js';
import { shareCreateForm } from './share-create-form.svelte.js';
import { shareEdit } from './share-edit.svelte.js';
import { shareRelayAddress } from './share-relay-address.svelte.js';
import ControlId from './ControlId.svelte';
import ShareCreateForm from './ShareCreateForm.svelte';
import ShareEditPanel from './ShareEditPanel.svelte';
import css from '../../ported/packages/experimental/liveshare/src/client/ShareDialog.module.css';
let { sessionId, sessionTitle, defaultRelay, shares, onManage, onClose, t } = $props();
let link = $state('');
let error = $state('');
let copied = $state(false);
let copiedLoginLink = $state();
// The four control ids the original hooks take from useId(), one ControlId ($props.id()) each.
const controlIds = $state({ createMode: '', createCapabilities: '', editCapabilities: '', editMode: '' });

const relay = shareRelayAddress({
  get shares() { return shares; }, get sessionId() { return sessionId; },
  get defaultRelay() { return defaultRelay; }, get t() { return t; },
});
const identity = ownerIdentityLogin({
  get shares() { return shares; }, get relay() { return relay.effectiveRelay; }, get t() { return t; },
  onVerified: () => {
    relay.setReverify(false);
    relay.resetPermission();
  },
});
const edit = shareEdit({
  get shares() { return shares; }, get sessionId() { return sessionId; },
  onLink: (next) => { link = link || next; }, get t() { return t; },
  get capabilityControlId() { return controlIds.editCapabilities; }, get shareModeControlId() { return controlIds.editMode; },
});
const saveRelay = (relayUrl) => relay.save(relayUrl, {
  verified: identity.status.state === 'verified',
  refresh: identity.refresh,
});
const onCreated = async (data, info) => {
  link = data.link;
  await edit.adoptCreated(data, info.reportedMode, info.allowsFork);
};
const createForm = shareCreateForm({
  get shares() { return shares; }, get sessionId() { return sessionId; }, get sessionTitle() { return sessionTitle; },
  get connectivity() { return relay.connectivity; }, get permission() { return relay.permission; },
  get ownerIdentity() { return identity.status; }, get offered() { return edit.offered; },
  testConnectivity: () => relay.testConnectivity(), testPermission: () => relay.testPermission(),
  onError: (message) => { error = message; }, onCreated, identityStateLine: () => identity.stateLine(),
  get t() { return t; },
  get sessionModeControlId() { return controlIds.createMode; }, get capabilityControlId() { return controlIds.createCapabilities; },
});

const copy = async () => {
  const ok = await writeClipboard(link);
  copied = ok;
  error = ok ? '' : t('dialog.copyFailed');
};
const copyLoginLink = async (url) => {
  const ok = await writeClipboard(url);
  copiedLoginLink = ok ? url : undefined;
  error = ok ? '' : t('dialog.copyFailed');
};
const requestClose = () => {
  if (createForm.isCreating()) return;
  if (edit.dirty && !edit.discardWarned) {
    edit.warnDiscard();
    return;
  }
  onClose();
};
const canConfigure = () => mayCreateShare(identity.status);
const activeLogin = () => {
  const login = identity.login;
  return login === undefined || login.phase === 'verified' || !relay.named || relay.draftUnsaved() ? undefined : login;
};
const manualLogin = $derived(activeLogin()?.link);
const statusLine = () => {
  const attempt = activeLogin();
  if (attempt !== undefined) return identity.line(attempt.phase, attempt.failure);
  if (!relay.named || relay.draftUnsaved()) {
    return relay.draftUnsaved() ? t('dialog.relayUnsavedHint') : t('dialog.addressHint');
  }
  if (relay.reverify) return t('dialog.relayReverify');
  if (relay.connectivity === 'testing') return t('dialog.connectivityChecking');
  if (relay.connectivity === 'unreachable') return relay.connectivityError;
  if (relay.connectivity !== 'ok') return t('dialog.connectivityChecking');
  if (!canConfigure()) return identity.stateLine();
  if (relay.permission === 'checking') return t('dialog.permissionChecking');
  if (relay.permission === 'blocked' || relay.permission === 'warn') return relay.permissionError;
  if (relay.permission === 'ok') return t('dialog.permissionOk');
  return t('dialog.permissionPending');
};
const statusClass = () => {
  const attempt = activeLogin();
  if (attempt !== undefined) return attempt.phase === 'failed' ? css.testWarn : css.description;
  if (!relay.named || relay.draftUnsaved() || relay.reverify) return relay.reverify ? css.testWarn : css.description;
  if (relay.connectivity === 'unreachable') return css.testFail;
  if (relay.connectivity !== 'ok') return css.description;
  if (!canConfigure()) return css.testWarn;
  if (relay.permission === 'blocked') return css.testFail;
  if (relay.permission === 'warn') return css.testWarn;
  if (relay.permission === 'ok') return css.testOk;
  return css.description;
};
const statusAlerts = () => activeLogin()?.phase === 'failed';
const createBlockedReason = () => {
  if (!relay.named || relay.draftUnsaved()) return t('dialog.addressHint');
  if (relay.connectivity === 'unreachable') return relay.connectivityError;
  if (!canConfigure()) return identity.stateLine();
  if (relay.permission === 'blocked') return relay.permissionError;
  return undefined;
};
const mayVerify = () => relay.named && !relay.draftUnsaved() && relay.connectivity === 'ok';

// The permission check follows sign-in (deps of the original: connectivity, identity state, permission).
$effect(() => {
  const connectivity = relay.connectivity, state = identity.status.state, permission = relay.permission;
  if (connectivity !== 'ok' || state !== 'verified' || permission !== 'idle') return;
  untrack(() => { void relay.testPermission(); });
});
</script>
<ControlId bind:id={controlIds.createMode} /><ControlId bind:id={controlIds.createCapabilities} /><ControlId bind:id={controlIds.editCapabilities} /><ControlId bind:id={controlIds.editMode} /><Modal open headless onClose={requestClose} title={t('dialog.title')} className={css.modal}><div class={css.panel}><header class={css.panelHeader}><div class={css.panelTitleBlock}><h2 class={css.panelTitle}>{t('dialog.title')}</h2><span class={css.sessionTitle} title={sessionTitle}>{sessionTitle}</span></div><Tooltip label={t('dialog.help')} side="bottom">{#snippet children(attach, events)}<button type="button" class={css.iconAction} aria-label={t('dialog.help')} use:attach {...events({})}><IconQuestionOutlineRegular size={14} /></button>{/snippet}</Tooltip><span class={css.headerGap}></span>{#if onManage !== undefined}<button type="button" class={css.textAction} disabled={createForm.busy} onclick={onManage}>{t('dialog.manage')}</button>{/if}<button type="button" class={css.iconAction} aria-label={t(link === '' ? 'dialog.cancel' : 'dialog.done')} onclick={requestClose}><IconCloseOutlineRegular size={14} /></button></header><div class={css.body}><div class={css.field}><span class={css.label}>{t('dialog.relay')}</span><div class={css.linkRow}><Input className={css.relayInput} value={relay.draft} attach={mirrorValue(relay.draft)} disabled={relay.busy} aria-label={t('dialog.relay')} title={relay.draft} placeholder={t('dialog.relayUnset')} oninput={(event) => { relay.editDraft(event.target.value); }} onblur={() => { if (relay.draft.trim() !== '' && (!relay.named || relay.draftUnsaved())) void saveRelay(relay.draft); }} onkeydown={(event) => { if (event.key === 'Enter') { event.preventDefault(); void saveRelay(relay.draft); } }} /></div>{#if relay.draftUnsaved()}<span class={css.hint}>{t('dialog.relayUnsavedHint')}</span>{/if}{#if relay.error !== ''}<span class={css.testFail} role="alert">{relay.error}</span>{/if}</div>{#if link !== ''}<div class={css.field}><span class={css.label}>{t('dialog.shareLink')}</span><div class={css.linkRow}><Input className={css.relayInput} value={link} attach={mirrorValue(link)} readonly aria-label={t('dialog.shareLink')} onfocus={(event) => { event.target.select(); }} /><Button variant="outline" onclick={() => { void copy(); }}>{t(copied ? 'dialog.copied' : 'dialog.copy')}</Button></div><span class={css.hint}>{t('dialog.linkHelp')}</span></div>{/if}<div class={css.accountRow}>{#if identity.status.state === 'verified'}{#if identity.status.avatarUrl !== undefined}<img class={css.identityAvatar} src={identity.status.avatarUrl} alt="" />{/if}<span class={css.identityName} title={identity.tooltip()}>{identity.name()}</span><span class={css.headerGap}></span><button type="button" class={css.textAction} disabled={createForm.busy || identity.busy || !mayVerify()} title={mayVerify() ? undefined : t('dialog.identity.verifyBlocked')} onclick={identity.begin}>{t('dialog.identity.reverify')}</button>{:else if identity.needsVerification}<Button variant="primary" size="sm" disabled={createForm.busy || identity.busy || !mayVerify()} title={mayVerify() ? undefined : t('dialog.identity.verifyBlocked')} onclick={identity.begin}>{t('dialog.identity.verify')}</Button>{:else if identity.status.state === 'unknown'}<Button variant="ghost" size="sm" disabled={createForm.busy || !mayVerify()} title={mayVerify() ? undefined : t('dialog.identity.verifyBlocked')} onclick={() => { identity.refresh(); }}>{t('dialog.identity.retry')}</Button>{/if}</div><span class={statusClass()} role={statusAlerts() ? 'alert' : 'status'}>{statusLine()}</span>{#if manualLogin !== undefined}<div class={css.field}><span class={css.label}>{t('dialog.identity.loginLink')}</span><div class={css.linkRow}><Input className={css.relayInput} value={manualLogin} attach={mirrorValue(manualLogin)} readonly aria-label={t('dialog.identity.loginLink')} onfocus={(event) => { event.target.select(); }} /><Button variant="outline" onclick={() => { void copyLoginLink(manualLogin); }}>{t(copiedLoginLink === manualLogin ? 'dialog.copied' : 'dialog.copy')}</Button></div><span class={css.hint}>{t('dialog.identity.loginManual')}</span></div>{/if}{#if link === ''}<ShareCreateForm form={createForm} disabled={!canConfigure()} {t} />{/if}<ShareEditPanel visible={link !== ''} {edit} {t} />{#if createForm.modeOutcome === 'notGranted'}<p class={css.testWarn}>{t('dialog.sessionMode.notGranted')}</p>{/if}{#if error !== ''}<div class={css.error} role="alert">{error}</div>{/if}</div><footer class={css.panelFooter}>{#if link === ''}<Button variant="outline" disabled={createForm.busy} onclick={onClose}>{t('dialog.cancel')}</Button><Button variant="primary" disabled={createForm.busy || relay.testing || !relay.named || relay.draftUnsaved() || relay.connectivity === 'unreachable' || relay.permission === 'blocked' || !mayCreateShare(identity.status)} title={createBlockedReason()} onclick={() => { void createForm.create(); }}>{createForm.busy ? t('dialog.creating') : relay.testing ? t('dialog.testing') : t('dialog.create')}</Button>{:else}{#if edit.dirty}<span class={edit.discardWarned ? css.testWarn : css.hint}>{t(edit.discardWarned ? 'dialog.permissions.discard' : 'dialog.permissions.unsaved')}</span>{/if}<span class={css.headerGap}></span><Button variant="outline" onclick={requestClose}>{t('dialog.done')}</Button><Button variant="primary" disabled={!edit.dirty || edit.saveBusy || edit.editableShare === undefined} onclick={() => { void edit.savePermissions(); }}>{t(edit.saveBusy ? 'dialog.permissions.saving' : 'dialog.permissions.save')}</Button>{/if}</footer></div></Modal>
