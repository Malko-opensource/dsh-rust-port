// Port of packages/experimental/liveshare/src/client/owner-identity-login.ts (React hook useOwnerIdentityLogin):
// the owner identity the host reports for the Relay address in force and the sign-in attempt that verifies it.
// Call during component initialization with an options object whose getters read the current props ({shares, relay, t, onVerified}).
import { untrack } from 'svelte';
import { readOwnerIdentity, UNKNOWN_OWNER_IDENTITY } from '../../ported/packages/experimental/liveshare/src/client/owner-identity.ts';
import { beginOwnerLogin, hostOwnerLogin } from '../../ported/packages/experimental/liveshare/src/client/owner-login.ts';
import { identitySubjectLabel } from './shared.js';

export function ownerIdentityLogin(options) {
  let ownerIdentity = $state.raw(UNKNOWN_OWNER_IDENTITY);
  let identityRead = $state(0);
  let login = $state.raw();
  let loginAttempt;
  let activeRelay;

  // useLayoutEffect in the original: $effect.pre runs before the DOM update, like a layout effect.
  $effect.pre(() => {
    const relay = options.relay;
    untrack(() => {
      activeRelay = relay;
      login = undefined;
    });
    return () => {
      activeRelay = undefined;
      loginAttempt?.cancel();
      loginAttempt = undefined;
    };
  });

  $effect(() => {
    const relay = options.relay;
    const shares = options.shares;
    void identityRead;
    if (relay === undefined) return;
    let cancelled = false;
    const refresh = () => { if (!document.hidden) identityRead += 1; };
    untrack(() => {
      if (ownerIdentity.relay !== relay) ownerIdentity = { state: 'unknown', relay };
      const load = async () => {
        try {
          const reported = await shares.identity({ relay });
          if (!cancelled) ownerIdentity = readOwnerIdentity(reported.ok ? reported.value : undefined, relay);
        } catch {
          if (!cancelled) ownerIdentity = { state: 'unknown', relay };
        }
      };
      void load();
      window.addEventListener('focus', refresh);
      document.addEventListener('visibilitychange', refresh);
    });
    return () => {
      cancelled = true;
      window.removeEventListener('focus', refresh);
      document.removeEventListener('visibilitychange', refresh);
    };
  });

  const begin = () => {
    const { relay, onVerified } = options;
    if (relay === undefined || relay === '') return;
    loginAttempt?.cancel();
    loginAttempt = beginOwnerLogin({
      host: hostOwnerLogin(relay),
      page: window,
      report: (phase, failure, link) => {
        if (activeRelay !== relay) return;
        login = {
          phase,
          ...(failure === undefined ? {} : { failure }),
          ...(link === undefined ? {} : { link }),
        };
        if (phase === 'verified') {
          onVerified();
          identityRead += 1;
        }
      },
    });
  };

  const refresh = () => { identityRead += 1; };

  const name = () => {
    if (ownerIdentity.displayName !== undefined) return ownerIdentity.displayName;
    return ownerIdentity.subjectId === undefined ? '' : identitySubjectLabel(ownerIdentity.subjectId);
  };

  const stateLine = () => {
    const { t } = options;
    if (ownerIdentity.state === 'expired') return t('dialog.identity.expired');
    if (ownerIdentity.state === 'relay-changed') return t('dialog.identity.relayChanged');
    if (ownerIdentity.state === 'relay-unsupported') return t('dialog.identity.relayUnsupported');
    if (ownerIdentity.state === 'unverified') return t('dialog.identity.unverified');
    return t('dialog.identity.unknown');
  };

  const tooltip = () => {
    const { t } = options;
    if (ownerIdentity.state !== 'verified' || ownerIdentity.expiresAt === undefined) return undefined;
    const expiry = t('dialog.identity.expires', { time: new Date(ownerIdentity.expiresAt).toLocaleString() });
    return ownerIdentity.renewed === true ? `${expiry} · ${t('dialog.identity.renewed')}` : expiry;
  };

  const line = (phase, failure) => {
    const { t } = options;
    if (phase === 'opening') return t('dialog.identity.loginOpening');
    if (phase === 'waiting') return t('dialog.identity.loginWaiting');
    if (failure === 'expired') return t('dialog.identity.loginExpired');
    if (failure === 'mismatch') return t('dialog.identity.loginMismatch');
    if (failure === 'replayed') return t('dialog.identity.loginReplayed');
    if (failure === 'unavailable') return t('dialog.identity.loginUnavailable');
    return t('dialog.identity.loginFailed');
  };

  return {
    get status() { return ownerIdentity; },
    get login() { return login; },
    get busy() { return login !== undefined && login.phase !== 'failed' && login.phase !== 'verified'; },
    get needsVerification() {
      return ownerIdentity.state === 'expired' || ownerIdentity.state === 'unverified' || ownerIdentity.state === 'relay-changed';
    },
    refresh,
    begin,
    name,
    stateLine,
    tooltip,
    line,
  };
}
