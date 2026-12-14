<!-- Port of client-ui-forge/src/client/review-page/ReviewList.tsx: the review page's list column. -->
<script module>
  const SECTION = {
    'review-requested': 'reviewPage.section.reviewRequested',
    'authored': 'reviewPage.section.authored',
    'involved': 'reviewPage.section.involved',
  };
</script>
<script>
  import clsx from 'clsx';
  import Button from '../../../primitives/Button.svelte';
  import Input from '../../../primitives/Input.svelte';
  import Tooltip from '../../../primitives/Tooltip.svelte';
  import { IconChevronDownOutlineRegular, IconSearchOutlineRegular } from '../../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { textChange } from '../../shared/text-change.js';
  import { TextSearchIndex } from '../../../TextSearchIndex.ts';
  import RefreshGlyph from '../RefreshGlyph.svelte';
  import ListCompactItem from './ListCompactItem.svelte';
  import ListFilterMenu from './ListFilterMenu.svelte';
  import ListHostFailures from './ListHostFailures.svelte';
  import ListItem from './ListItem.svelte';
  import ListSkeletonItems, { SKELETON_ROWS } from './ListSkeletonItems.svelte';
  import { pastedUrl, reviewFailures, reviewRepositories, reviewSearchKeys, reviewSections } from '../../../client-modules/packages/experimental/client-ui-forge/src/client/review-page/review-lists.js';
  import loading from '../../../ported/packages/experimental/client-ui-forge/src/client/ChangesLoading.module.css';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let props = $props();
  // React's onChange of the search field, which reports a scripted change event as well as typing (text-change.js).
  const searchChange = textChange((event) => { props.onSearch(event.target.value); });
  const searchField = node => ({ destroy: searchChange(node) });
  const t = $derived(props.t);
  const frame = $derived(props.frame);
  const host = $derived(props.scope?.host ?? null);
  // Each section with its search index, rebuilt when the lists change; a blank search returns a list as built.
  const sections = $derived(reviewSections(frame, props.directOnly, host).map((section) =>
    ({ section, index: new TextSearchIndex(section.items ?? [], reviewSearchKeys) })));
  const failures = $derived(reviewFailures(frame, host));
  const pasted = $derived(pastedUrl(props.query));
  const named = $derived(reviewRepositories(frame).filter((item) => host === null || item.host === host));
  const qualified = $derived(named.length > 1);
  const hosted = $derived(new Set(named.map((item) => item.host)).size > 1);
  // A host whose first read of a list is still running: its rows are to come, so the count and the empty text wait.
  const awaits = (section) => section.pending && frame.reading;
  // Where no host listed anything and none is still to answer, the notices of the hosts that failed are all there is to show.
  const unread = $derived(frame !== undefined && failures.length > 0 && sections.every(({ section }) => section.items === null && !awaits(section)));
</script>
{#snippet searchIcon()}<IconSearchOutlineRegular size={16} />{/snippet}
<div class={css.list} data-forge-review-list=""><div class={css.listHeader}><h2 class={css.listTitle}>{t('reviewPage.title')}</h2><Tooltip label={t('reviewPage.refresh')} side="bottom">{#snippet children(attach, events)}<button type="button" class={css.iconButton} aria-label={t('reviewPage.refresh')} aria-disabled={props.refreshing} use:attach {...events({ onclick: props.onRefresh })}><RefreshGlyph busy={props.refreshing || frame?.reading === true} size={16} /></button>{/snippet}</Tooltip><ListFilterMenu frame={props.frame} scope={props.scope} repositories={props.repositories} directOnly={props.directOnly} view={props.view} onScope={props.onScope} onToggleDirect={props.onToggleDirect} onView={props.onView} {t} /></div><div class={css.search}><Input icon={searchIcon} value={props.query} placeholder={t('reviewPage.search')} aria-label={t('reviewPage.search')} attach={searchField} onKeyDown={(event) => {
  if (event.key === 'Enter' && pasted !== undefined) props.onSelect(pasted);
  if (event.key === 'Escape' && props.query !== '') props.onSearch('');
}} /></div><div class={css.listBody}>{#if pasted !== undefined}<button type="button" class={css.openUrl} onclick={() => { props.onSelect(pasted); }}>{t('reviewPage.openUrl', { url: pasted })}</button>{/if}{#if props.stopped !== null && frame === undefined}<div class={css.centered} role="status"><span>{t('reviewPage.streamFailed')}</span><Button size="sm" variant="outline" onClick={props.onRetry}>{t('retry')}</Button></div>{:else if frame === undefined}<div aria-busy="true" aria-label={t('reviewPage.loading')}><div class={css.skeletonHeader} aria-hidden="true"><span class={clsx(loading.fill, css.skeletonHeading)}></span></div><ListSkeletonItems view={props.view} count={SKELETON_ROWS.length} /></div>{:else if sections.length === 0}<div class={css.empty}><p class={css.emptyTitle}>{t('reviewPage.noHosts')}</p><p class={css.emptyHint}>{t('reviewPage.noHostsHint')}</p></div>{:else}{#if !unread}{#each sections as { section, index } (section.filter)}{@const open = props.folded[section.filter] !== true}{@const shown = index.search(props.query)}{@const awaited = awaits(section)}<section class={css.section} data-forge-review-section={section.filter}><button type="button" class={css.sectionHeader} aria-expanded={open} onclick={() => { props.onFold(section.filter); }}><IconChevronDownOutlineRegular size={12} className={clsx(css.chevron, !open && css.chevronClosed)} /><span class={css.sectionTitle}>{t(SECTION[section.filter])}</span>{#if section.items !== null && !awaited}<span class={css.sectionCount}>{section.total.toLocaleString()}</span>{/if}</button>{#if open}{#if shown.length > 0}<ul class={css.items} data-view={props.view}>{#each shown as item (item.summary.url)}{#if props.view === 'compact'}<ListCompactItem {item} filter={section.filter} selected={item.summary.url === props.selected} {qualified} {hosted} now={props.now} onSelect={props.onSelect} {t} />{:else}<ListItem {item} filter={section.filter} selected={item.summary.url === props.selected} {qualified} now={props.now} onSelect={props.onSelect} {t} />{/if}{/each}</ul>{:else if section.items !== null && !awaited}<p class={css.sectionEmpty}>{t(props.query.trim() === '' ? 'reviewPage.empty.section' : 'reviewPage.empty.search')}</p>{/if}{#if awaited}<div aria-busy="true"><ListSkeletonItems view={props.view} count={shown.length > 0 ? 1 : 3} /></div>{/if}{#if section.truncated && props.query.trim() === ''}<p class={css.sectionMore}>{t('reviewPage.truncated', { count: section.total - shown.length })}</p>{/if}{/if}</section>{/each}{/if}<ListHostFailures {failures} copyText={props.copyText} onOpenSettings={props.onOpenSettings} {t} />{/if}</div></div>
