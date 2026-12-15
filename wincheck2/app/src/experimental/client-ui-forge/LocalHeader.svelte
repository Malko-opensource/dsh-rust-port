<!-- Port of LocalHeader in client-ui-forge/src/client/ChangesTab.tsx: the local view's header, the head picker, then for
     the `branch` scope the base branch picker and, while a working tree is read, a note that uncommitted changes count;
     for another scope, what it compares. Writes and the create button belong to the Session's own checkout. -->
<script>
  import clsx from 'clsx';
  import Button from '../../primitives/Button.svelte';
  import { IconBranchOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { openChangeRequestOf } from '../../client-modules/packages/experimental/client-ui-forge/src/client/status.js';
  import BaseMenu from './BaseMenu.svelte';
  import HeadMenu from './HeadMenu.svelte';
  import { GIT_HEAD, SCOPE_NOTE } from './changes-view.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangesTab.module.css';
  // `commitMenu` is a snippet: the commit picker of the `branch` scope, left of the create button.
  let { state, scope, head, headMissing, base, baseLabel, missing, visible, diffBases, chooseHead, choose, commitMenu, bulk,
    createChangeRequest, t } = $props();
  const creatable = $derived(head === null && state !== null && state.repository !== null && openChangeRequestOf(state) === undefined);
  const checkout = $derived(state?.checkout.state === 'ready' ? state.checkout.checkout : null);
  const headRef = $derived(head?.ref ?? null);
  // As the original's callbacks, a new lister only when the read or the head changes.
  const listBases = $derived.by(() => {
    const read = diffBases, ref = headRef;
    return (query, signal) => read(ref, query, signal);
  });
  // Branches a reader can show: every branch but the one the Session has checked out, which is its own checkout's row.
  const listHeads = $derived.by(() => {
    const read = diffBases;
    return (query, signal) => read(null, query, signal);
  });
  // A branch that no worktree has checked out is read from its commits; a checkout's comparison counts its uncommitted changes.
  const committedOnly = $derived(head !== null && head.worktree === null);
</script>
<div class={css.header}><span class={css.headerIcon}><IconBranchOutlineRegular size={15} /></span><HeadMenu chosen={head} own={checkout?.branch ?? checkout?.commit ?? GIT_HEAD} missing={headMissing} {visible} list={listHeads} choose={chooseHead} {t} />{#if scope === 'branch'}<span class={css.headerArrow} aria-hidden="true">→</span><BaseMenu chosen={base} label={base?.name ?? (head === null ? state?.local?.base : baseLabel) ?? t('diff.base.automatic')} {missing} note={t(committedOnly ? 'diff.base.noteCommitted' : 'diff.base.note')} {visible} list={listBases} {choose} {t} />{#if !committedOnly}<span class={clsx(css.headerNote, css.headerSuffix)}>{t('diff.base.uncommitted')}</span>{/if}{:else}<span class={css.headerNote}>{t(SCOPE_NOTE[scope])}</span>{/if}{#if scope === 'branch' || creatable || bulk !== null}<span class={css.headerEnd} data-forge-header-buttons={scope === 'branch' ? undefined : ''}>{#if scope === 'branch'}{@render commitMenu?.()}{/if}{#if bulk !== null}<Button size="sm" variant="outline" className={css.headerAction} disabled={bulk.disabled} data-forge-write-all="" onClick={bulk.run}>{bulk.label}</Button>{/if}{#if creatable}<Button size="sm" variant="outline" className={css.headerAction} onClick={createChangeRequest}>{t('changes.local.create')}</Button>{/if}</span>{/if}</div>
