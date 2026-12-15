<!-- Port of client-ui-forge/src/client/HeadMenu.tsx: picker of the branch the local changes view shows. -->
<script>
  import BranchPicker from './BranchPicker.svelte';
  import { branchSearchStatus, createBranchPicker } from './branch-search.svelte.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/BaseMenu.module.css';
  let { chosen, own, missing, visible, list, choose, t } = $props();
  const state = createBranchPicker(() => visible, () => list);
  const value = $derived(state.listing?.ok === true ? state.listing.value : null);
  const needle = $derived(state.query.trim().toLowerCase());
  const matches = name => name.toLowerCase().includes(needle);
  const options = branches => branches.filter(branch => matches(branch.name)).map(branch => ({
    key: branch.ref,
    name: branch.name,
    value: { ref: branch.ref, name: branch.name, worktree: branch.worktree ?? null },
    ...(branch.worktree === undefined ? {} : { tag: t('checkout.worktree'), title: branch.worktree }),
  }));
  const groups = $derived([
    // The own row's tag names it, so its group shows no heading.
    { id: 'own', label: t('diff.head.own'), plain: true, options: matches(own) ? [{ key: '', name: own, value: null, tag: t('diff.head.own') }] : [] },
    // What a reader looks at is usually a local branch, so the local group comes before the remote one.
    { id: 'local', label: t('diff.base.local'), options: options(value?.local ?? []) },
    { id: 'remote', label: t('diff.base.remote'), options: options(value?.remote ?? []) },
  ].filter(group => group.options.length > 0));
  const name = $derived(chosen?.name ?? own);
  const status = $derived(branchSearchStatus({ listing: state.listing, empty: groups.length === 0, retry: state.retry, className: css.status, t }));
</script>
<BranchPicker {state} label={t('diff.head.aria', { head: name })} {name} {missing} anchorClassName={css.headAnchor} triggerMark={{ 'data-forge-head': chosen?.ref ?? '' }} menuMark={{ 'data-forge-head-menu': '' }} searchLabel={t('diff.base.search')} {status} {groups} chosen={chosen?.ref ?? ''} {choose} note={t('diff.head.note')} />
