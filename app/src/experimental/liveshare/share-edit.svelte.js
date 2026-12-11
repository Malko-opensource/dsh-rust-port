// Port of useShareEdit (ShareEditPanel.tsx): the stored share's permission record, the owner's unsaved picks,
// and the save that writes them. Call during component initialization with an options object whose getters
// read the current values ({shares, sessionId, onLink, t}). Fields of the hook's result are getters.
import { untrack } from 'svelte';
import { readAccess, readOfferedPlugins, readPluginAccess, readViewerPolicies }
  from '../../client-modules/packages/experimental/liveshare/src/client/share-types.js';
import { readSessionMode } from '../../ported/packages/experimental/liveshare/src/client/viewer-capabilities.ts';
import { sameKeys, selectionForOffered, selectionKeys }
  from '../../projected-ui/packages/experimental/liveshare/src/client/ShareCapabilitiesPicker/values.js';
import { controlId } from './shared.js';

export function shareEdit(options) {
  let confirmedAccess = $state.raw();
  let offered = $state.raw([]);
  let storedPluginAccess = $state('none');
  let storedCapabilities = $state.raw([]);
  let storedExpiresAt = $state();
  let storedPermission = $state.raw({ fork: false });
  let pickedPluginAccess = $state();
  let pickedCapabilities = $state.raw();
  let pickedMode = $state();
  let pickedFork = $state();
  let pickedExpiry = $state(false);
  let saveBusy = $state(false);
  let saveNotice = $state('');
  let saveError = $state('');
  let discardWarned = $state(false);
  const capabilityControlId = controlId();
  const shareModeControlId = controlId();
  let editableShare = $state();
  let permissionShare;

  const adoptStored = (share) => {
    confirmedAccess = readAccess(share.access);
    const mode = readSessionMode(share.sessionMode);
    storedPermission = { ...(mode === undefined ? {} : { mode }), fork: share.allowsFork === true };
    storedPluginAccess = readPluginAccess(share.viewerPluginAccess);
    storedCapabilities = readViewerPolicies(share.viewerPlugins);
    storedExpiresAt = share.expiresAt;
  };

  const adoptShare = (share) => {
    permissionShare = share.shareId;
    editableShare = share.shareId;
    options.onLink(share.link);
    adoptStored(share);
    pickedPluginAccess = undefined;
    pickedCapabilities = undefined;
    pickedMode = undefined;
    pickedFork = undefined;
    pickedExpiry = false;
    discardWarned = false;
  };

  const readShareRecord = async (shareId) => {
    try {
      const listed = await options.shares.list();
      if (!listed.ok) return undefined;
      return listed.value.shares.find(share => share.shareId === shareId);
    } catch (_sharesUnavailable) {
      return undefined;
    }
  };

  const refreshShare = async (shareId) => {
    const fresh = await readShareRecord(shareId);
    if (fresh !== undefined) adoptShare(fresh);
  };

  const pluginAccess = () => pickedPluginAccess ?? storedPluginAccess;
  const capabilities = () => pickedCapabilities ?? selectionForOffered(offered, storedCapabilities);
  const shareMode = () => pickedMode ?? storedPermission.mode;
  const shareFork = () => pickedFork ?? storedPermission.fork;
  const dirty = $derived(pluginAccess() !== storedPluginAccess
    || (pickedCapabilities !== undefined
      && !sameKeys(
        selectionKeys(offered, selectionForOffered(offered, pickedCapabilities)),
        selectionKeys(offered, storedCapabilities),
      ))
    || shareMode() !== storedPermission.mode
    || shareFork() !== storedPermission.fork
    || (pickedExpiry && storedExpiresAt !== undefined));

  // Poll the owner's shares every 3s (deps of the original effect: sessionId, shares).
  $effect(() => {
    const sessionId = options.sessionId;
    const shares = options.shares;
    let cancelled = false;
    const load = async () => {
      let listed;
      try {
        listed = await shares.list();
      } catch (_pollFailed) {
        return;
      }
      if (cancelled || !listed.ok) return;
      const existing = listed.value.shares.find(share =>
        share.sessionId === sessionId || share.sessionIds.includes(sessionId));
      if (existing !== undefined) {
        options.onLink(existing.link);
        confirmedAccess = readAccess(existing.access);
        if (permissionShare !== existing.shareId) {
          saveNotice = '';
          saveError = '';
          adoptShare(existing);
        } else if (!untrack(() => dirty)) {
          adoptShare(existing);
        }
      }
    };
    untrack(() => { void load(); });
    const timer = setInterval(() => { void load(); }, 3000);
    return () => {
      cancelled = true;
      clearInterval(timer);
    };
  });

  // The offer list is read once per shares service.
  $effect(() => {
    const shares = options.shares;
    let cancelled = false;
    const load = async () => {
      let offeredNow;
      try {
        offeredNow = await shares.capabilities();
      } catch (_hostUnanswered) {
        return;
      }
      if (!cancelled && offeredNow.ok) offered = readOfferedPlugins(offeredNow.value.capabilities);
    };
    untrack(() => { void load(); });
    return () => { cancelled = true; };
  });

  const pickChanged = () => {
    saveNotice = '';
    saveError = '';
    discardWarned = false;
  };

  const savePermissions = async () => {
    const { shares, t } = options;
    const shareId = editableShare;
    if (saveBusy || shareId === undefined) return;
    // The values this save writes are the ones on screen when it started, like the hook's render closure.
    const mode = shareMode(), fork = shareFork(), expiry = pickedExpiry, access = pluginAccess(),
      chosen = capabilities(), offeredNow = offered, storedAccess = storedPluginAccess;
    saveBusy = true;
    saveNotice = '';
    saveError = '';
    let permissionSaved = false;
    try {
      const permission = await shares.updatePermissions({
        shareId,
        ...(mode === undefined ? {} : { sessionMode: mode }),
        allowsFork: fork,
        ...(expiry ? { ttlMinutes: null } : {}),
      });
      if (!permission.ok) throw new Error('session permission rejected');
      permissionSaved = true;
      const selected = selectionForOffered(offeredNow, chosen);
      if (offeredNow.length > 0 || access !== storedAccess) {
        const endpoints = await shares.setCapabilities({
          shareId,
          viewerPluginAccess: access,
          viewerPlugins: selected,
        });
        if (!endpoints.ok) throw new Error('capability selection rejected');
      }
      storedPermission = { ...(mode === undefined ? {} : { mode }), fork };
      storedPluginAccess = access;
      storedCapabilities = selected;
      pickedPluginAccess = undefined;
      pickedCapabilities = undefined;
      pickedMode = undefined;
      pickedFork = undefined;
      pickedExpiry = false;
      discardWarned = false;
      saveNotice = t('dialog.permissions.saved');
      await refreshShare(shareId);
    } catch {
      if (!permissionSaved) {
        saveError = t('dialog.permissions.failed');
      } else {
        saveError = t('dialog.permissions.partial');
        const fresh = await readShareRecord(shareId);
        if (fresh !== undefined) adoptStored(fresh);
      }
    } finally {
      saveBusy = false;
    }
  };

  const adoptCreated = async (created, reportedMode, allowsFork) => {
    confirmedAccess = readAccess(created.access);
    storedPermission = { ...(reportedMode === undefined ? {} : { mode: reportedMode }), fork: allowsFork };
    storedPluginAccess = 'none';
    storedCapabilities = [];
    storedExpiresAt = undefined;
    pickedPluginAccess = undefined;
    pickedCapabilities = undefined;
    pickedMode = undefined;
    pickedFork = undefined;
    pickedExpiry = false;
    saveNotice = '';
    saveError = '';
    await refreshShare(created.shareId);
  };

  return {
    get access() { return confirmedAccess; },
    get offered() { return offered; },
    get pluginAccess() { return pluginAccess(); },
    get capabilities() { return capabilities(); },
    get shareMode() { return shareMode(); },
    get shareFork() { return shareFork(); },
    get editableShare() { return editableShare; },
    get expiresAt() { return storedExpiresAt; },
    get dirty() { return dirty; },
    get discardWarned() { return discardWarned; },
    get saveBusy() { return saveBusy; },
    get saveNotice() { return saveNotice; },
    get saveError() { return saveError; },
    capabilityControlId,
    shareModeControlId,
    pickPluginAccess: (next) => { pickChanged(); pickedPluginAccess = next; },
    pickCapabilities: (next) => { pickChanged(); pickedCapabilities = next; },
    pickMode: (next) => { pickChanged(); pickedMode = next; },
    pickFork: (next) => { pickChanged(); pickedFork = next; },
    clearExpiry: () => { pickChanged(); pickedExpiry = true; },
    savePermissions,
    warnDiscard: () => { discardWarned = true; },
    adoptCreated,
  };
}
