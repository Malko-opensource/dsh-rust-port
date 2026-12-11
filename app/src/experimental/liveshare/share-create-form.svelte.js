// Port of useShareCreateForm (ShareCreateForm.tsx): the create form's picks and its ordered create flow.
// Call during component initialization with an options object whose getters read the current values
// ({shares, sessionId, sessionTitle, connectivity, permission, ownerIdentity, offered, testConnectivity,
// testPermission, onError, onCreated, identityStateLine, t}). Fields of the hook's result are getters.
import { mayCreateShare } from '../../ported/packages/experimental/liveshare/src/client/owner-identity.ts';
import { readSessionMode } from '../../ported/packages/experimental/liveshare/src/client/viewer-capabilities.ts';
import { selectionForOffered } from '../../projected-ui/packages/experimental/liveshare/src/client/ShareCapabilitiesPicker/values.js';
import { controlId } from './shared.js';

export function shareCreateForm(options) {
  let busy = $state(false);
  let pluginAccess = $state('none');
  let capabilities = $state.raw([]);
  let sessionMode = $state('view');
  let allowsFork = $state(false);
  let modeOutcome = $state();
  let creating = false;
  const sessionModeControlId = controlId();
  const capabilityControlId = controlId();

  const create = async () => {
    const o = options;
    const { shares, sessionId, sessionTitle, connectivity, permission, ownerIdentity, offered,
      testConnectivity, testPermission, onError, onCreated, identityStateLine, t } = o;
    if (creating) return;
    if (!mayCreateShare(ownerIdentity)) {
      onError(identityStateLine());
      return;
    }
    creating = true;
    // The picks this attempt sends are the ones on screen when it started, like the hook's render closure.
    const requestedMode = sessionMode, requestedFork = allowsFork, access = pluginAccess, picked = capabilities;
    try {
      busy = true;
      onError('');
      if (connectivity !== 'ok' && !(await testConnectivity())) return;
      if (permission !== 'ok' && permission !== 'warn' && !(await testPermission())) return;
      const created = await shares.create({
        sessionId,
        sessionTitle,
        sessionMode: requestedMode,
        allowsFork: requestedFork,
      });
      if (!created.ok) {
        onError(created.error.code === 'liveshareShares/owner-state-held'
          ? t('dialog.ownerStateHeld')
          : t('dialog.hostUnavailable'));
        return;
      }
      const data = created.value;
      const reported = readSessionMode(data.sessionMode);
      modeOutcome = reported === requestedMode ? 'granted' : 'notGranted';
      const selected = selectionForOffered(offered, picked);
      if (offered.length > 0 && access !== 'none') {
        try {
          const endpoints = await shares.setCapabilities({
            shareId: data.shareId,
            viewerPluginAccess: access,
            viewerPlugins: selected,
          });
          if (!endpoints.ok) onError(t('dialog.capabilities.createFailed'));
        } catch {
          onError(t('dialog.capabilities.createFailed'));
        }
      }
      await onCreated(data, { reportedMode: reported, requestedMode, allowsFork: requestedFork });
    } catch {
      onError(t('dialog.hostUnavailable'));
    } finally {
      creating = false;
      busy = false;
    }
  };

  return {
    get busy() { return busy; },
    get sessionMode() { return sessionMode; },
    get allowsFork() { return allowsFork; },
    get pluginAccess() { return pluginAccess; },
    get capabilities() { return capabilities; },
    get offered() { return options.offered; },
    get modeOutcome() { return modeOutcome; },
    sessionModeControlId,
    capabilityControlId,
    setSessionMode: (mode) => { sessionMode = mode; },
    setAllowsFork: (value) => { allowsFork = value; },
    setPluginAccess: (access) => { pluginAccess = access; },
    setCapabilities: (next) => { capabilities = next; },
    create,
    isCreating: () => creating,
  };
}
