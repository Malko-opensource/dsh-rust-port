<!-- Port of client-ui-forge/src/client/SessionHoverForge.tsx: the forge section of a Session row's hover card. -->
<script module>
  /** Change requests the hover card lists before naming how many more there are. */
  export const HOVER_CHANGE_REQUEST_LIMIT = 3;
</script>
<script>
  import { IconBranchOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { branchLabel } from '../../client-modules/packages/experimental/client-ui-forge/src/branch-name.js';
  import { TONE_LABEL } from '../../client-modules/packages/experimental/client-ui-forge/src/client/status.js';
  import ChangeRequestGlyph from './ChangeRequestGlyph.svelte';
  import { CHECKS_LABEL, rowChecks, sessionFacts, stateLine } from './session-list.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/SessionList.module.css';
  let { sessionId, useSessions, useStates, t } = $props();
  const facts = $derived(sessionFacts(useSessions, useStates, sessionId));
  const shown = $derived(facts.changeRequests.slice(0, HOVER_CHANGE_REQUEST_LIMIT));
  const omitted = $derived(facts.changeRequests.length - shown.length);
  const worktree = $derived(facts.worktree);
</script>
{#if worktree !== null || facts.changeRequests.length > 0}<div class={css.hover} data-forge-session-hover="">{#if worktree !== null}<div class={css.hoverItem}><span class={css.hoverIcon} aria-hidden="true"><IconBranchOutlineRegular size={12} /></span><span class={css.hoverBody}><span class={css.hoverBranch}>{worktree.branch}</span><span class={css.hoverNote}>{t('checkout.worktreeFrom', { base: worktree.from === null ? worktree.baseCommit.slice(0, 7) : branchLabel(worktree.from) })}</span></span></div>{/if}{#each shown as entry (entry.url)}{@const checks = rowChecks(entry)}<div class={css.hoverItem} data-forge-session-hover-change={entry.tone}><span class={css.hoverIcon} data-tone={entry.tone} aria-hidden="true"><ChangeRequestGlyph tone={entry.tone} tinted={false} size={12} /></span><span class={css.hoverBody}><span class={css.hoverTitle}>{entry.state === undefined ? entry.url : '#' + entry.state.number + ' ' + entry.state.title}</span><span class={css.hoverNote}><span aria-hidden="true">{t(TONE_LABEL[entry.tone])}{#if checks !== 'none'}<span class={css.hoverSeparator}>·</span>{/if}{#if checks !== 'none'}<span data-checks={checks}>{t(CHECKS_LABEL[checks])}</span>{/if}</span><span class={css.visuallyHidden}>{stateLine(entry, t, TONE_LABEL)}</span></span></span></div>{/each}{#if omitted > 0}<div class={css.hoverMore}>{t('list.more', { count: omitted })}</div>{/if}</div>{/if}
