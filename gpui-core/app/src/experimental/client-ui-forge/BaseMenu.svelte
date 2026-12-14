<!-- Port of client-ui-forge/src/client/BaseMenu.tsx: the base branch picker of the local changes view's `branch` scope. -->
<script>
  import BranchPicker from './BranchPicker.svelte';
  import { branchSearchStatus, createBranchPicker } from './branch-search.svelte.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/BaseMenu.module.css';
  let { chosen, label, missing, note, visible, list, choose, t } = $props();
  const state = createBranchPicker(() => visible, () => list);
  const value = $derived(state.listing?.ok === true ? state.listing.value : null);
  const needle = $derived(state.query.trim().toLowerCase());
  const matches = name => name.toLowerCase().includes(needle);
  const automatic = $derived(value?.automatic ?? null);
  const branchOption = branch => ({ key: branch.ref, name: branch.name, value: branch });
  const groups = $derived([
    {
      id: 'automatic',
      label: t('diff.base.automatic'),
      // The automatic row's tag names it, so its group shows no heading.
      plain: true,
      options: automatic === null || !matches(automatic.name) ? [] : [{
        key: '', name: automatic.name, value: null, tag: t(automatic.worktree ? 'diff.base.worktree' : 'diff.base.automatic'),
      }],
    },
    {
      id: 'remote',
      label: t('diff.base.remote'),
      // The automatic fork point of a code host's default branch is the same comparison as choosing that branch.
      options: (value?.remote ?? [])
        .filter(branch => matches(branch.name) && (automatic === null || automatic.worktree || branch.name !== automatic.name))
        .map(branchOption),
    },
    { id: 'local', label: t('diff.base.local'), options: (value?.local ?? []).filter(branch => matches(branch.name)).map(branchOption) },
  ].filter(group => group.options.length > 0));
  const status = $derived(branchSearchStatus({ listing: state.listing, empty: groups.length === 0, retry: state.retry, className: css.status, t }));
</script>
<BranchPicker {state} label={t('diff.base.aria', { base: label })} name={label} {missing} anchorClassName={css.anchor} triggerMark={{ 'data-forge-base': chosen?.ref ?? '' }} menuMark={{ 'data-forge-base-menu': '' }} searchLabel={t('diff.base.search')} {status} {groups} chosen={chosen?.ref ?? ''} {choose} {note} />
