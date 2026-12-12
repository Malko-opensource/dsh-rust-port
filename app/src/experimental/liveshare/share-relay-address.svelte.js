// Port of packages/experimental/liveshare/src/client/share-relay-address.ts (React hook useShareRelayAddress):
// the share dialog's Relay address, its connectivity check and its publish-permission check.
// Call during component initialization with an options object whose getters read the current props ({shares, sessionId, defaultRelay, t});
// the returned object exposes the same fields as the hook's result through getters.
import { untrack } from 'svelte';

export function shareRelayAddress(options) {
  let relayState = $state.raw();
  let relayDraft = $state(untrack(() => options.defaultRelay));
  let relayEdited = false;
  let relayBusy = $state(false);
  let relayError = $state('');
  let relayNotice = $state('');
  let relayReverify = $state(false);
  let connectivity = $state('idle');
  let connectivityError = $state('');
  let permission = $state('idle');
  let permissionError = $state('');
  let checkedAddress;

  $effect(() => {
    const shares = options.shares;
    let cancelled = false;
    const load = async () => {
      let current;
      try {
        current = await shares.relay();
      } catch (_readFailed) {
        return;
      }
      if (cancelled || !current.ok) return;
      relayState = {
        ...(current.value.override === undefined ? {} : { override: current.value.override }),
        ...(current.value.effective === undefined ? {} : { effective: current.value.effective }),
      };
    };
    untrack(() => { void load(); });
    return () => { cancelled = true; };
  });

  const effectiveRelay = () => relayState?.effective;
  const relayNamed = () => effectiveRelay() !== undefined && effectiveRelay() !== '';
  const effective = () => effectiveRelay() ?? options.defaultRelay;

  $effect(() => {
    const address = effective();
    untrack(() => {
      if (relayEdited || address === '') return;
      if (relayDraft !== address) relayDraft = address;
    });
  });

  // Known original behaviour (share-relay-address.ts): every probe answer commits, so a late answer from an
  // earlier probe can overwrite a newer result. Kept for parity; see the late-commit test in liveshare.test.js.
  const testConnectivity = async (address = effective()) => {
    const { shares, t } = options;
    checkedAddress = address;
    connectivity = 'testing';
    connectivityError = '';
    try {
      const probe = await shares.testRelay();
      if (!probe.ok) {
        connectivity = 'unreachable';
        connectivityError = t('dialog.hostUnavailable');
        return false;
      }
      const detail = probe.value.error ?? '';
      if (probe.value.ok || probe.value.httpReachable) {
        connectivity = 'ok';
        return true;
      }
      connectivity = 'unreachable';
      connectivityError = detail === '' ? t('dialog.testFail') : detail;
      return false;
    } catch {
      connectivity = 'unreachable';
      connectivityError = t('dialog.hostUnavailable');
      return false;
    }
  };

  const testPermission = async () => {
    const { shares, sessionId, t } = options;
    permission = 'checking';
    permissionError = '';
    try {
      const probe = await shares.testPublish({ sessionId });
      if (!probe.ok) {
        permission = 'warn';
        permissionError = t('dialog.hostUnavailable');
        return true;
      }
      const detail = probe.value.error ?? '';
      if (probe.value.ok) {
        permission = 'ok';
        return true;
      }
      if (probe.value.blocking) {
        permission = 'blocked';
        permissionError = detail === '' ? t('dialog.permissionFailed') : detail;
        return false;
      }
      permission = 'warn';
      permissionError = detail === '' ? t('dialog.testWarn') : detail;
      return true;
    } catch {
      permission = 'warn';
      permissionError = t('dialog.hostUnavailable');
      return true;
    }
  };

  const save = async (relayUrl, identity) => {
    const { shares, t } = options;
    if (relayBusy) return;
    const value = relayUrl.trim();
    if (!/^https?:\/\/\S+$/u.test(value)) {
      relayError = t('dialog.relayInvalid');
      return;
    }
    const previous = effective();
    relayBusy = true;
    relayError = '';
    relayNotice = '';
    try {
      const saved = await shares.setRelay({ relayUrl: value });
      if (!saved.ok) {
        relayError = saved.error.code === 'liveshareShares/invalid-relay-url'
          ? t('dialog.relayInvalid')
          : t('dialog.hostUnavailable');
        return;
      }
      const savedAddress = saved.value.effective ?? value;
      relayState = {
        ...(saved.value.override === undefined ? {} : { override: saved.value.override }),
        effective: savedAddress,
      };
      relayDraft = savedAddress;
      relayEdited = false;
      relayNotice = t('dialog.relaySaved');
      permission = 'idle';
      permissionError = '';
      relayReverify = savedAddress !== previous && identity.verified;
      identity.refresh();
      await testConnectivity(savedAddress);
    } catch {
      relayError = options.t('dialog.hostUnavailable');
    } finally {
      relayBusy = false;
    }
  };

  const draftUnsaved = () => relayDraft.trim() !== '' && relayDraft.trim() !== effective();

  $effect(() => {
    // Dependencies of the original: the address in force, the draft, and whether the host named one.
    void effective(); void relayDraft; void relayNamed();
    untrack(() => {
      if (!relayNamed() || draftUnsaved() || checkedAddress === effective()) return;
      void testConnectivity();
    });
  });

  const editDraft = (value) => {
    relayEdited = true;
    relayDraft = value;
    relayError = '';
    relayNotice = '';
    relayReverify = false;
  };

  const resetPermission = () => {
    permission = 'idle';
    permissionError = '';
  };

  return {
    get draft() { return relayDraft; },
    get busy() { return relayBusy; },
    get error() { return relayError; },
    get notice() { return relayNotice; },
    get reverify() { return relayReverify; },
    get effectiveRelay() { return effectiveRelay(); },
    get named() { return relayNamed(); },
    get effective() { return effective(); },
    get connectivity() { return connectivity; },
    get connectivityError() { return connectivityError; },
    get permission() { return permission; },
    get permissionError() { return permissionError; },
    get testing() { return connectivity === 'testing' || permission === 'checking'; },
    get permissionPassed() { return permission === 'ok' || permission === 'warn'; },
    draftUnsaved,
    editDraft,
    setReverify: (value) => { relayReverify = value; },
    resetPermission,
    testConnectivity,
    testPermission,
    save,
  };
}
