<!-- Port of FilterMenu in client-ui-forge/src/client/review-page/ReviewList.tsx: view, host or repository, team requests. -->
<script>
  import clsx from 'clsx';
  import Menu from '../../../primitives/Menu.svelte';
  import Tooltip from '../../../primitives/Tooltip.svelte';
  import { IconCheckOutlineRegular, IconFlatListOutlineRegular, IconFolderCloseRegular, IconLayersOutlineRegular, IconSlidersTwoOutlineRegular, IconUserOutlineRegular, IconUsersOutlineRegular } from '../../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { mergeRepositories, reviewRepositories, sameScope, scopeRepository } from '../../../client-modules/packages/experimental/client-ui-forge/src/client/review-page/review-lists.js';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { frame, scope, repositories, directOnly, view, onScope, onToggleDirect, onView, t } = $props();
  let open = $state(false);
  const repository = $derived(scopeRepository(scope));
  // Lists read in one repository name only that one, so the menu offers the repositories remembered from the lists of
  // every repository, with those the shown lists name and the chosen one, which stays offered while its lists are empty.
  const offered = $derived(mergeRepositories(repositories, reviewRepositories(frame), repository === null ? [] : [repository]));
  const hosts = $derived([...new Set(offered.map((item) => item.host))]);
  // Before any list of every repository was read, the offer is still growing.
  const reading = $derived(repositories.length === 0 && (frame === undefined || frame.reading));
  const all = $derived(t('reviewPage.filter.allRepositories'));
  // A row's id is its place among the choices, which the selection reads back.
  const menu = $derived.by(() => {
    const choices = [];
    const choice = (value, text, nested) => ({ id: `scope:${choices.push(value) - 1}`, label: (anchor) => chosen(anchor, () => ({ text, chosen: sameScope(value, scope), nested })) });
    const items = [
      { type: 'label', id: 'view', text: t('reviewPage.filter.view') },
      { id: 'view:detailed', label: t('reviewPage.filter.detailed'), icon: layersIcon },
      { id: 'view:compact', label: t('reviewPage.filter.compact'), icon: listIcon },
      { type: 'separator', id: 'repository-separator' },
      { type: 'label', id: 'repository-label', text: t('reviewPage.filter.repository') },
      {
        id: 'repository',
        icon: folderIcon,
        label: repositoryRow,
        submenu: [
          { id: 'scope:', label: (anchor) => chosen(anchor, () => ({ text: all, chosen: scope === null, nested: false })) },
          { type: 'separator', id: 'repo-separator' },
          ...hosts.flatMap((host) => [
            ...hosts.length > 1 ? [choice({ host }, host, false)] : [],
            ...offered.filter((item) => item.host === host).map((item) => choice(item, `${item.owner}/${item.name}`, hosts.length > 1)),
          ]),
          ...reading ? [{ type: 'label', id: 'repo-reading', text: t('reviewPage.loading') }] : [],
        ],
      },
      { type: 'separator', id: 'requests-separator' },
      { type: 'label', id: 'requests', text: t('reviewPage.filter.requests') },
      { id: 'requests:all', label: t('reviewPage.filter.teamRequests'), icon: usersIcon },
      { id: 'requests:direct', label: t('reviewPage.filter.directOnly'), icon: userIcon },
    ];
    return { items, choices };
  });
  const active = $derived(scope !== null || directOnly);
</script>
<!-- A submenu row's label with the tick a chosen row shows, since a submenu does not mark its own choice. -->
{#snippet chosen(row)}<span class={css.menuRow} data-chosen={row.chosen ? '' : undefined}><span class={row.nested ? css.menuNested : undefined}>{row.text}</span>{#if row.chosen}<IconCheckOutlineRegular size={14} className={css.menuCheck} />{/if}</span>{/snippet}
{#snippet repositoryRow()}<span class={css.menuRow}><span>{t('reviewPage.filter.repository')}</span><span class={css.menuValue}>{scope === null ? all : repository === null ? scope.host : `${repository.owner}/${repository.name}`}</span></span>{/snippet}
{#snippet layersIcon()}<IconLayersOutlineRegular />{/snippet}
{#snippet listIcon()}<IconFlatListOutlineRegular />{/snippet}
{#snippet folderIcon()}<IconFolderCloseRegular />{/snippet}
{#snippet usersIcon()}<IconUsersOutlineRegular />{/snippet}
{#snippet userIcon()}<IconUserOutlineRegular />{/snippet}
{#snippet anchor()}<Tooltip label={t('reviewPage.filter')} side="bottom">{#snippet children(attach, events)}<button type="button" class={clsx(css.iconButton, active && css.iconButtonActive)} aria-label={t('reviewPage.filter')} aria-haspopup="menu" aria-expanded={open} use:attach {...events({ onclick: () => { open = !open; } })}><IconSlidersTwoOutlineRegular size={16} /></button>{/snippet}</Tooltip>{/snippet}
<Menu {open} onClose={() => { open = false; }} portal dense align="end" submenuBackLabel={t('reviewPage.filter.back')} {anchor} items={menu.items} selectedIds={[`view:${view}`, directOnly ? 'requests:direct' : 'requests:all']} onSelect={(id) => {
  open = false;
  if (id === 'view:detailed' || id === 'view:compact') onView(id === 'view:compact' ? 'compact' : 'detailed');
  else if (id === 'requests:all' || id === 'requests:direct') {
    if ((id === 'requests:direct') !== directOnly) onToggleDirect();
  } else {
    // Menu never selects a submenu parent, so every remaining row is a `scope:` row.
    onScope(menu.choices[Number(id.slice('scope:'.length) || NaN)] ?? null);
  }
}} />
