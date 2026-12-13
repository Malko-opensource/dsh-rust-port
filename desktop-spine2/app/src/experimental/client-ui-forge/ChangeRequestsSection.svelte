<!-- Port of ChangeRequestsSection in client-ui-forge/src/client/ChangeRequestsSection.tsx: the Session's change request cards. -->
<script module>
  /** Cards the list shows before its fold control holds the rest back. */
  const FOLD_LIMIT = 3;
  function signInNeedOf(state) {
    const { repository, readiness } = state;
    if (repository === null || readiness === null || readiness.state === 'ready') return null;
    return { host: repository.host, readiness };
  }
</script>
<script>
  import FactoryOutlet from '../../FactoryOutlet.svelte';
  import HoverCardGroup from '../../primitives/HoverCardGroup.svelte';
  import { defaultExpanded } from '../../client-modules/packages/experimental/client-ui-forge/src/client/status.js';
  import ChangeRequestCard from './ChangeRequestCard.svelte';
  import SignInRow from './SignInRow.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  // renderSlot returns slot requests (ForwardSlot in the card); renderFactorySlot returns factory requests (FactoryOutlet).
  let props = $props();
  const t = $derived(props.t);
  const snapshot = $derived(props.usePanel(current => current));
  const locale = $derived(props.useLocale(value => value));
  const coarsePointer = $derived(props.useMediaQuery('(pointer: coarse)'));
  const chosen = $derived(props.useStore(current => current.expanded));
  const unfolded = $derived(props.useStore(current => current.unfolded));
  const state = $derived(snapshot.state);
  const signIn = $derived(state === null ? null : signInNeedOf(state));
  const actions = $derived({
    openLink: props.openLink, copyLink: props.copyText, retry: () => { void props.refresh(); }, remove: props.remove, markReady: props.markReady,
    merge: props.merge, autoMerge: props.autoMerge, readChecks: props.readChecks, rerunChecks: props.rerunChecks, requestReviews: props.requestReviews,
    reviewerCandidates: props.reviewerCandidates, updateBranch: props.updateBranch,
    viewChanges: (entry) => {
      props.viewChanges(entry);
      props.dismissOverlay();
    },
    renderActions: owner => props.renderSlot('forge.change-request.card.actions', owner),
    renderDetails: details => props.renderFactorySlot('conversation.session.panel.details', details),
  });
  const defaults = $derived(state === null ? new Set() : defaultExpanded(state.changeRequests));
  const expanded = (url) => chosen[url] ?? defaults.has(url);
  const toggle = (url) => { props.actions.toggled(url, !expanded(url)); };
  const now = $derived.by(() => { void snapshot; return Date.now(); });
  const foldable = $derived(state !== null && state.changeRequests.length > FOLD_LIMIT);
  const shown = $derived(state === null ? [] : foldable && !unfolded ? state.changeRequests.slice(0, FOLD_LIMIT) : state.changeRequests);
  const label = $derived(state === null ? '' : unfolded ? t('fold.less') : t('fold.more', { count: state.changeRequests.length - FOLD_LIMIT }));
</script>
{#if state !== null && (signIn !== null || state.changeRequests.length !== 0)}<div class={css.cards} data-forge-panel="">{#if signIn !== null}<SignInRow need={signIn} copyText={props.copyText} {t} />{/if}{#if shown.length > 0}<!-- Moving between cards swaps their hover cards without another dwell. --><HoverCardGroup><ul class={css.list}>{#each shown as entry (entry.url)}<ChangeRequestCard {entry} expanded={expanded(entry.url)} onToggle={() => { toggle(entry.url); }} {now} {actions} {locale} {coarsePointer} {t} />{/each}</ul></HoverCardGroup>{/if}{#if foldable}<FactoryOutlet request={props.renderFactorySlot('conversation.session.panel.fold', { expanded: unfolded, label, name: t('fold.name', { label }), onToggle: () => { props.actions.unfoldedSet(!unfolded); } })} />{/if}</div>{/if}
