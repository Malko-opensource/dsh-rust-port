<!-- Port of WorktreeMenu in client-ui-forge/src/client/WorktreeToggle.tsx: the base branch menu with the naming entry. -->
<script>
  import clsx from 'clsx';
  import Menu from '../../primitives/Menu.svelte';
  import MenuItemButton from '../../primitives/MenuItemButton.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import {
    IconBranchOutlineRegular, IconCheckOutlineRegular, IconChevronDownOutlineRegular, IconEditOutlineRegular, IconPlusOutlineRegular,
  } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import BranchSearchStatus from './BranchSearchStatus.svelte';
  import { branchSearchStatus, createBranchSearch } from './branch-search.svelte.js';
  import { baseTextOf, nameParts, namedTipOf, refOf } from './worktree-option.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/WorktreeToggle.module.css';
  let { from, name, held, bases, choose, nameBranch, t } = $props();
  /** Id of the footer row that opens the naming dialog. */
  const NAME_ENTRY = 'name';
  let open = $state(false);
  const search = createBranchSearch(() => open, () => bases);
  const chosen = $derived(refOf(from));
  const close = () => {
    open = false;
    search.reset();
  };
  const pick = (ref) => {
    close();
    if (ref !== chosen) choose(ref);
  };
  const value = $derived(search.listing?.ok === true ? search.listing.value : null);
  const needle = $derived(search.query.trim().toLowerCase());
  const matches = (branch) => branch.name.toLowerCase().includes(needle);
  const pinned = $derived(value === null ? [] : [
    ...value.current === null ? [] : [{ branch: value.current, tag: t('worktree.currentBranch') }],
    ...value.defaults.map(({ remote, ...branch }) => ({ branch, remote, tag: t('worktree.remoteDefault') })),
  ].filter(row => matches(row.branch)));
  const local = $derived((value?.local ?? []).filter(matches).map(branch => ({ branch })));
  const remotes = $derived((value?.remotes ?? []).map(remote => ({
    ...remote, rows: remote.branches.filter(matches).map(branch => ({ branch, remote: remote.name })),
  })).filter(remote => remote.rows.length > 0));
  const empty = $derived(pinned.length === 0 && local.length === 0 && remotes.length === 0);
  const status = $derived(branchSearchStatus({ listing: search.listing, empty, retry: search.retry, className: css.status, t }));
  const baseText = $derived(baseTextOf(from, t));
  const label = $derived(name === null ? baseText : namedTipOf(name, from, t));
  const footer = $derived([{ id: NAME_ENTRY, icon: name === null ? plusIcon : editIcon, label: nameEntry }]);
</script>
{#snippet branchIcon()}<IconBranchOutlineRegular size={14} />{/snippet}
{#snippet plusIcon()}<IconPlusOutlineRegular size={14} />{/snippet}
{#snippet editIcon()}<IconEditOutlineRegular size={14} />{/snippet}
{#snippet nameEntry()}<span class={css.option} data-forge-worktree-name-entry=""><span class={css.footerLabel}>{t(name === null ? 'worktree.name.add' : 'worktree.name.label')}</span><span class={clsx(css.footerValue, name !== null && css.footerName)}>{name ?? t('worktree.name.auto')}</span></span>{/snippet}
{#snippet branchRows(rows)}{#each rows as { branch, remote, tag } (branch.ref)}{@const selected = branch.ref === chosen}{@const parts = nameParts(branch, remote)}<MenuItemButton icon={branchIcon} current={selected} onSelect={() => { pick(branch.ref); }}>{#snippet children()}<span class={css.option} data-forge-worktree-base={branch.ref}><span class={css.optionName}>{#if parts.prefix !== ''}<span class={css.remotePrefix}>{parts.prefix}</span>{/if}{parts.rest}</span>{#if tag !== undefined}<span class={css.tag}>{tag}</span>{/if}{#if selected}<IconCheckOutlineRegular size={14} className={css.check} />{/if}</span>{/snippet}</MenuItemButton>{/each}{/snippet}
{#snippet anchor()}<Tooltip {label} side="bottom" portal delayMs={500}>{#snippet children(attach, events)}<button type="button" class={clsx(css.base, name !== null && css.named)} aria-haspopup="menu" aria-expanded={open} aria-label={label} data-forge-base-branch="" disabled={held} use:attach {...events({ onclick: () => { if (open) close(); else open = true; } })}>{#if name === null}<span class={css.baseLabel}>{baseText}</span>{:else}<span class={css.nameLabel}>{name}</span><span class={css.fromLabel}>{` · ${baseText}`}</span>{/if}<IconChevronDownOutlineRegular size={12} className={clsx(css.chevron, open && css.chevronOpen)} /></button>{/snippet}</Tooltip>{/snippet}
{#snippet body()}<div class={css.menuRoot} data-forge-worktree-menu=""><div class={css.rows}>{#if status != null}<BranchSearchStatus {status} />{:else}{#if pinned.length > 0}<div role="group" aria-label={t('worktree.pinned')}>{@render branchRows(pinned)}</div>{/if}{#if local.length > 0}<div role="group" aria-label={t('diff.base.local')}><div class={css.groupLabel} role="presentation">{t('diff.base.local')}</div>{@render branchRows(local)}</div>{/if}{#each remotes as remote (remote.name)}<div role="group" aria-label={t('worktree.remoteGroup', { remote: remote.name })}><div class={css.groupLabel} role="presentation"><span class={css.groupName}>{t('worktree.remoteGroup', { remote: remote.name })}</span>{#if remote.repository !== null}<span class={css.groupRepository}>{remote.repository}</span>{/if}</div>{@render branchRows(remote.rows)}</div>{/each}{/if}</div></div>{/snippet}
<Menu {open} side="bottom" align="end" portal dense className={css.anchor} listClassName={css.menu} onClose={close} search={{ label: t('diff.base.search'), value: search.query, onChange: search.setQuery, skipAutoFocusOnTouch: true }} {footer} onSelect={() => { close(); nameBranch(); }} {anchor} children={body} />
