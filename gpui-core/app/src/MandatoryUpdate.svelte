<script>
  import {onMount, tick} from 'svelte';
  import {invoke} from '@tauri-apps/api/core';

  let state = $state.raw();
  let pending = $state();
  let actionError = $state('');
  let copyStatus = $state('');
  let openedPage = $state(false);
  let address = $state();
  let panel = $state();
  let showAddress = $state(false);
  const policy = $derived(state?.policy);
  const update = $derived(state?.update);
  const text = $derived(state?.locale.messages);
  const downloading = $derived(update?.phase === 'downloading' || update?.phase === 'verifying');
  const retryDownload = $derived(update?.phase === 'error' && update.failure?.startsWith('download'));
  const offered = $derived(update?.phase === 'available' || retryDownload);
  const status = $derived.by(() => {
    if (!text) return '';
    if (update.phase === 'downloading') return text.updateDownloading.replace('{percent}', String(Math.floor(update.percent ?? 0)));
    if (update.phase === 'verifying') return text.updateVerifying;
    if (policy.checking || update.phase === 'checking') return text.updateChecking;
    if (policy.error === 'authentication-required') return text.policyLoginRequired;
    if (policy.error) return text.mandatoryUnavailable;
    if (update.phase === 'installing') return text.mandatoryInspecting;
    if (update.phase === 'ready') return text.mandatoryReady;
    if (update.phase === 'error' && update.canInstall) return text.mandatoryInstallFailed;
    if (retryDownload) return text.mandatoryDownloadFailed;
    if (update.phase === 'idle') return text.mandatoryNoRelease;
    return '';
  });

  function receive(value) {
    const first = state === undefined;
    if (state?.policy.page !== value.policy.page) {
      actionError = '';
      openedPage = false;
      copyStatus = '';
      showAddress = false;
    }
    state = value;
    document.documentElement.lang = value.locale.id;
    document.title = value.locale.messages.mandatoryTitle;
    if (first) void tick().then(() => panel?.focus());
  }

  onMount(() => {
    let active = true;
    let revision = 0;
    const statusEvent = 'desktop:mandatory-update-status';
    const updateStatus = ({detail}) => {
      revision++;
      receive(detail);
    };
    window.addEventListener(statusEvent, updateStatus);
    const initialRevision = revision;
    void invoke('mandatory_update_status').then(initial => {
      if (active && initialRevision === revision) receive(initial);
    }).catch(error => { if (active) console.error('Unable to load mandatory update status', error); });
    return () => {
      active = false;
      window.removeEventListener(statusEvent, updateStatus);
    };
  });

  async function perform(action, version) {
    if (pending) return;
    pending = action;
    actionError = '';
    try {
      await invoke('mandatory_update_action', {action, version});
      if (action === 'page') openedPage = true;
    } catch {
      actionError = action === 'page' ? text.mandatoryPageFailed : text.mandatoryActionFailed;
      if (action === 'page') showAddress = true;
    } finally {
      pending = undefined;
    }
  }

  async function copy() {
    const page = policy?.page;
    if (!page) return;
    try {
      await navigator.clipboard.writeText(page);
      copyStatus = text.mandatoryCopied;
    } catch {
      copyStatus = text.mandatoryCopyFailed;
      showAddress = true;
      await tick();
      address?.focus();
      address?.select();
    }
  }
</script>

{#if text}
  <div class="panel" bind:this={panel} tabindex="-1" role="alertdialog" aria-modal="true" aria-labelledby="title" aria-describedby="detail" aria-busy={Boolean(pending)}>
    <header><h1 id="title">{policy.title ?? text.mandatoryTitle}</h1></header>
    <p id="detail">{policy.detail ?? text.mandatoryDetail}</p>
    {#if update.version}<p>{text.mandatoryVersion.replace('{version}', update.version)}</p>{/if}
    {#if status}<p role="status" aria-live="polite">{status}</p>{/if}
    {#if update.phase === 'downloading'}
      <progress max="100" value={update.percent ?? undefined} aria-label={status}></progress>
    {/if}
    {#if actionError}<p class="error" role="alert">{actionError}</p>{/if}
    <div class="actions">
      {#if update.canInstall && update.version}
        <button type="button" class="primary" disabled={Boolean(pending)}
          onclick={() => perform('install', update.version)}>{text.installAndRestart}</button>
      {:else if offered && update.version}
        <button type="button" class="primary" disabled={Boolean(pending)}
          onclick={() => perform('download', update.version)}>{retryDownload ? text.updateRetry : text.updateDownload}</button>
      {/if}
      <button type="button" disabled={Boolean(pending) || downloading || policy.checking}
        onclick={() => perform('refresh')}>{text.mandatoryRefresh}</button>
      {#if policy.page}
        <button type="button" disabled={Boolean(pending)} onclick={() => perform('page')}>{openedPage ? text.mandatoryReopen : text.mandatoryPage}</button>
        <button type="button" onclick={copy}>{text.mandatoryCopy}</button>
      {/if}
    </div>
    {#if openedPage && !actionError && policy.page}<p>{text.mandatoryOpenHelp}</p>{/if}
    {#if copyStatus}<p role="status">{copyStatus}</p>{/if}
    {#if showAddress && policy.page}
      <label>{text.mandatoryAddress}
        <textarea bind:this={address} value={policy.page} readonly rows="3" spellcheck="false"></textarea>
      </label>
    {/if}
  </div>
{/if}

<style>
  .panel {
    width: min(34rem, calc(100vw - 2rem));
    max-height: calc(100dvh - 2rem);
    padding: 1.5rem;
    overflow: auto;
    border-radius: 1.25rem;
    background: var(--dsw-alias-bg-layer-1);
    outline: none;
  }
  p + p { margin-block-start: .65rem; }
  p { white-space: pre-wrap; overflow-wrap: anywhere; }
  .actions { display: flex; flex-wrap: wrap; gap: .5rem; margin-block: 1rem .5rem; }
  .error { color: var(--dsw-alias-text-error, #aa263a); }
  progress, textarea { width: 100%; }
  textarea { display: block; box-sizing: border-box; }
</style>
