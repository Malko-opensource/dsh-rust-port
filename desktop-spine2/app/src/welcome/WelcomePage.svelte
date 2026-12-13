<script>
import {untrack} from "svelte";
import {popupRef} from "../primitives/popup-dom.svelte.js";
import Toast from "../primitives/Toast.svelte";
import StateDot from "../primitives/StateDot.svelte";
import brand from "./assets/welcome-brand.svg?no-inline";
let {api} = $props();
let m = $derived(api.messages);
let expiryNotice = $state.raw(false);
function setExpiryNotice(next) { expiryNotice = typeof next==="function" ? next(expiryNotice) : next; }
let page = $state.raw('entry');
function setPage(next) { page = typeof next==="function" ? next(page) : next; }
const pageRef = popupRef('entry');
const visiblePage = popupRef('entry');
let attempt = $state.raw(null);
function setAttempt(next) { attempt = typeof next==="function" ? next(attempt) : next; }
const attemptRef = popupRef(null);
let starting = $state.raw(false);
function setStarting(next) { starting = typeof next==="function" ? next(starting) : next; }
let cancelling = $state.raw(false);
function setCancelling(next) { cancelling = typeof next==="function" ? next(cancelling) : next; }
let copyFeedback = $state.raw({ status: 'idle' });
function setCopyFeedback(next) { copyFeedback = typeof next==="function" ? next(copyFeedback) : next; }
let copyState = $derived(copyFeedback.status);
let draft = $state.raw('');
function setDraft(next) { draft = typeof next==="function" ? next(draft) : next; }
let error = $state.raw('');
function setError(next) { error = typeof next==="function" ? next(error) : next; }
let busy = $state.raw(false);
function setBusy(next) { busy = typeof next==="function" ? next(busy) : next; }
const busyRef = popupRef(false);
const mounted = popupRef(true);
const revision = popupRef(0);
const input = popupRef(null);
const keyButton = popupRef(null);
const focusEntry = popupRef(false);
let hookInput0 = $derived(api);
let hookInput1 = $derived(m.welcomeTitle);
$effect(() => { void hookInput0; void hookInput1; return untrack(() => {
        mounted.current = true;
        document.documentElement.lang = api.id;
        document.title = m.welcomeTitle;
        const takeNotice = () => {
            void api.takeNotice().then((notice) => {
                if (mounted.current && notice === 'session-expired')
                    setExpiryNotice(true);
            }).catch((_closedChannel) => {
            });
        };
        takeNotice();
        const stop = api.onAccountState((state) => {
            revision.current++;
            takeNotice();
            showAccount(state);
        });
        return () => { mounted.current = false; stop(); };
    }); });
let hookInput2 = $derived(page);
let hookInput3 = $derived(api);
$effect(() => { void hookInput2; void hookInput3; return untrack(() => {
        if (page === 'entry' && visiblePage.current !== 'entry')
            void api.analytics?.('auth_page_view', {});
        visiblePage.current = page;
        if (page === 'key')
            input.current?.focus();
        else if (page === 'entry' && focusEntry.current) {
            focusEntry.current = false;
            keyButton.current?.focus();
        }
    }); });
let hookInput4 = $derived(copyFeedback);
$effect(() => { void hookInput4; return untrack(() => {
        if (copyState !== 'copied' && copyState !== 'failed')
            return;
        const timer = setTimeout(() => { setCopyFeedback({ status: 'idle' }); }, 2000);
        return () => { clearTimeout(timer); };
    }); });
let phase = $derived(starting ? 'initializing' : attempt?.phase ?? 'failed');
let waiting = $derived(phase === 'waiting-browser');
let failed = $derived(phase === 'expired' || phase === 'failed');
let title = $derived(phase === 'initializing' ? m.welcomeAuthStarting
        : waiting ? m.welcomeAuthWaiting : phase === 'expired' ? m.welcomeAuthExpired
            : phase === 'failed' ? m.welcomeAuthFailed : m.welcomeAuthExchanging);
let heading = $derived(page === 'entry' ? 'welcome-heading' : page === 'key' ? 'key-title' : 'auth-status');
function navigate(next) {
        pageRef.current = next;
        setPage(next);
    }
function showAccount(state) {
        if (pageRef.current === 'key' || (state.attempt === null && pageRef.current === 'entry'))
            return;
        attemptRef.current = state.attempt;
        setAttempt(state.attempt);
        setStarting(false);
        setCopyFeedback({ status: 'idle' });
        navigate(state.attempt === null || state.attempt.phase === 'cancelled' ? 'entry' : 'account');
    }
async function saveKey(event) {
        event.preventDefault();
        if (busyRef.current)
            return;
        void api.analytics?.('api_key_save_click', {});
        const value = draft.trim();
        if (!/^[\x21-\x7e]+$/.test(value) || /^[A-Z][A-Z0-9_]*=[^=]/.test(value)
            || ((value.startsWith('"') || value.startsWith("'") || value.charCodeAt(0) === 96) && value.at(-1) === value[0])) {
            setError(value === '' ? m.welcomeKeyBlank : m.welcomeKeyInvalid);
            input.current?.focus();
            return;
        }
        busyRef.current = true;
        setBusy(true);
        setError('');
        try {
            const result = await api.saveApiKey(value);
            if (!mounted.current)
                return;
            if (result.ok)
                setDraft('');
            else
                setError(m.welcomeKeyFailed);
        }
        catch {
            if (mounted.current)
                setError(m.welcomeKeyFailed);
        }
        finally {
            busyRef.current = false;
            if (mounted.current)
                setBusy(false);
        }
    }
async function skip() {
        if (busyRef.current)
            return;
        busyRef.current = true;
        setBusy(true);
        try {
            await api.skip();
            if (mounted.current)
                setDraft('');
        }
        catch {
            if (mounted.current)
                setError(m.welcomeContinueFailed);
        }
        finally {
            busyRef.current = false;
            if (mounted.current)
                setBusy(false);
        }
    }
async function start() {
        navigate('account');
        setStarting(true);
        setAttempt(null);
        attemptRef.current = null;
        const current = ++revision.current;
        try {
            const state = await api.startSignIn();
            if (mounted.current && revision.current === current)
                showAccount(state);
        }
        catch {
            if (mounted.current && revision.current === current)
                setStarting(false);
        }
    }
async function cancel() {
        if (cancelling || attemptRef.current === null)
            return;
        setCancelling(true);
        const current = ++revision.current;
        let state;
        try {
            state = await api.cancelSignIn(attemptRef.current.id);
        }
        catch (_cancelFailed) {
        }
        finally {
            if (mounted.current)
                setCancelling(false);
        }
        if (state !== undefined && mounted.current && revision.current === current)
            showAccount(state);
    }
async function copyLink() {
        const current = attemptRef.current;
        if (current?.phase !== 'waiting-browser' || (copyState === 'busy' || copyState === 'copied'))
            return;
        setCopyFeedback({ status: 'busy' });
        try {
            await api.copySignInLink(current.id);
            if (mounted.current && attemptRef.current === current)
                setCopyFeedback({ status: 'copied' });
        }
        catch {
            if (mounted.current && attemptRef.current === current)
                setCopyFeedback({ status: 'failed' });
        }
    }
</script>
{#if expiryNotice}<Toast text={m.welcomeSessionExpired} onDone={() => { setExpiryNotice(false); }}></Toast>{/if}
<div class="titlebar" aria-hidden="true"></div>
<main class="welcome" aria-labelledby={heading}>
  <img class="brand" src={brand} alt={m.welcomeBrand} width="472" height="40" />
  <div id="tagline" class="tagline" hidden={page !== 'entry'}>
    <h1 id="welcome-heading"><span>{m.welcomeTaglineBefore}</span><em>{m.welcomeTaglineBrand}</em><span>{m.welcomeTaglineAfter}</span></h1>
    <p id="welcome-description">{m.welcomeDescription}</p>
  </div>
  <form id="key-form" class="key-form" hidden={page !== 'key'} novalidate onsubmit={(event) => { void saveKey(event); }} aria-busy={busy}>
    <header class="key-heading">
      <h1 id="key-title">{m.welcomeKeyTitle}</h1>
      <p id="key-description">{m.welcomeKeyDescription}</p>
    </header>
    <div class="key-field">
      <label class="visually-hidden" for="key-input">{m.welcomeKeyPlaceholder}</label>
      <input bind:this={input.current} id="key-input" type="password" autocomplete="new-password" autocapitalize="off" spellcheck={false} required aria-describedby="key-description key-error" aria-invalid={error !== ''} placeholder={m.welcomeKeyPlaceholder} value={draft} disabled={busy} oninput={(event) => { setDraft(event.target.value); setError(''); }} />
      <p id="key-error" class="key-error" role="alert" hidden={error === ''}>{error}</p>
    </div>
  </form>
  <section id="auth-page" class={`key-heading ${waiting ? 'auth-waiting' : phase === 'expired' ? 'auth-expired' : ''}`} hidden={page !== 'account'} aria-live="polite">
    <h1 id="auth-status">{title}</h1>
    <p id="auth-description" hidden={!waiting && phase !== 'expired'}>{waiting ? m.welcomeAuthWaitingDescription : m.welcomeAuthExpiredDescription}</p>
    <button id="auth-copy" class="copy-link" type="button" hidden={!waiting} disabled={!waiting || (copyState === 'busy' || copyState === 'copied')} onclick={() => { void copyLink(); }}>{copyState === 'copied' ? m.welcomeAuthCopied : copyState === 'failed' ? m.welcomeAuthCopyFailed : m.welcomeAuthCopyLink}</button>
  </section>
  <div id="auth-actions" class="actions" hidden={page !== 'account'}>
    <button id="auth-loading" class="primary" type="button" hidden={failed} disabled aria-label={m.welcomeAuthExchanging}><StateDot state="ongoing" size={16} className="welcome-loading"></StateDot></button>
    <button id="auth-retry" class="primary" type="button" hidden={!failed} onclick={() => { void api.analytics?.('auth_page_click', { button_name: 'sign_in' }); void start(); }}>{m.welcomeAuthRetry}</button>
    <button id="auth-api-key" class="secondary" type="button" hidden={!failed} onclick={() => { void api.analytics?.('auth_page_click', { button_name: 'api-key' }); navigate('key'); }}>{m.welcomeApiKey}</button>
    <button id="auth-cancel" class="secondary" type="button" hidden={failed} disabled={cancelling || phase === 'committing' || phase === 'succeeded' || (phase === 'initializing' && !attempt?.id)} onclick={() => { void cancel(); }}>{m.welcomeAuthCancel}</button>
  </div>
  <div id="entry-actions" class="actions" hidden={page !== 'entry'}>
    <button id="sign-in" class="primary" type="button" onclick={() => { void api.analytics?.('auth_page_click', { button_name: 'sign_in' }); void start(); }}>{m.welcomeSignIn}</button>
    <button bind:this={keyButton.current} id="api-key" class="secondary" type="button" onclick={() => { void api.analytics?.('auth_page_click', { button_name: 'api-key' }); navigate('key'); }}>{m.welcomeApiKey}</button>
  </div>
  <div id="key-actions" class="actions" hidden={page !== 'key'}>
    <button id="save-key" class="primary" type="submit" form="key-form" disabled={busy || draft.trim() === ''}>{m.welcomeKeySave}</button>
    <button id="skip-key" class="secondary" type="button" disabled={busy} onclick={() => { void skip(); }}>{m.welcomeKeyLater}</button>
    <button id="back-to-login" class="back" type="button" disabled={busy} onclick={() => {
            if (busyRef.current)
                return;
            setDraft('');
            setError('');
            focusEntry.current = true;
            navigate('entry');
        }}>{m.welcomeKeyBack}</button>
  </div>
</main>
