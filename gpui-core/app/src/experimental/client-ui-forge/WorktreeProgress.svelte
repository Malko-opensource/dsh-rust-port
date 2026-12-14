<!-- Port of client-ui-forge/src/client/WorktreeProgress.tsx: the card above the composer for a Session's worktree. -->
<script module>
  /** The running attempt, else the failed or stopped one a message waits after, or undefined without either. */
  function creationOf(worktree) {
    const { creation, failure, waiting } = worktree;
    if (creation !== null) return { ...creation, state: 'running', message: null, exists: false };
    if (waiting !== 'creation') return undefined;
    if (failure !== null) return { ...failure, state: 'failed', held: false };
    return { state: 'stopped', phase: 'prepare', branch: null, from: worktree.request?.from ?? null, fetch: false, message: null, exists: false, held: false };
  }
</script>
<script>
  import CreationCard from './CreationCard.svelte';
  import MissingCard from './MissingCard.svelte';
  // usePanel(selector) is the bound panel snapshot hook (a reactive read in Svelte).
  let { usePanel, stop, retry, withdraw, request, restore, leave, t } = $props();
  const worktree = $derived(usePanel(snapshot => snapshot.state?.worktree ?? null));
  const creation = $derived(worktree === null ? undefined : creationOf(worktree));
</script>
{#if worktree !== null}{#if creation !== undefined}<CreationCard {creation} open={worktree.request} prefix={worktree.namePrefix} {stop} {retry} {withdraw} {request} {t} />{:else if worktree.missing !== null && worktree.created !== null}<MissingCard created={worktree.created} missing={worktree.missing} restoration={worktree.restoration} waiting={worktree.waiting === 'restoration'} {restore} {leave} {t} />{/if}{/if}
