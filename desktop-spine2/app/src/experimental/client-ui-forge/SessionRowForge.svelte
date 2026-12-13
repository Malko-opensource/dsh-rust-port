<!-- Port of client-ui-forge/src/client/SessionRowForge.tsx: a Session row's forge icons. -->
<script>
  import { IconBranchOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { TONE_LABEL } from '../../client-modules/packages/experimental/client-ui-forge/src/client/status.js';
  import ChangeRequestGlyph from './ChangeRequestGlyph.svelte';
  import { rowChecks, sessionFacts, stateLine } from './session-list.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/SessionList.module.css';
  let { sessionId, useSessions, useStates, t } = $props();
  const facts = $derived(sessionFacts(useSessions, useStates, sessionId));
  const top = $derived(facts.changeRequests[0]);
  const checks = $derived(top === undefined ? 'none' : rowChecks(top));
</script>
{#if facts.worktree !== null}<span class={css.icon} role="img" aria-label={t('list.worktree')} data-forge-row-worktree=""><IconBranchOutlineRegular size={13} /></span>{/if}{#if top !== undefined}<span class={css.icon} role="img" aria-label={t('change.stateAria', { state: stateLine(top, t, TONE_LABEL) })} data-forge-row-change={top.tone}><ChangeRequestGlyph tone={top.tone} tinted={top.tone === 'merged' || top.tone === 'closed'} size={14} checks={checks === 'none' ? undefined : checks} /></span>{/if}
