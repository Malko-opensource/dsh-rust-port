<!-- Port of ReviewerSearch in client-ui-forge/src/client/ChangeRequestOverview.tsx: the searchable accounts of a review request. -->
<script>
  import { onMount, untrack } from 'svelte';
  import Button from '../../primitives/Button.svelte';
  import Input from '../../primitives/Input.svelte';
  import MenuItemButton from '../../primitives/MenuItemButton.svelte';
  import StateDot from '../../primitives/StateDot.svelte';
  import { IconSearchOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { searchFieldKeyDown } from '../../client-modules/packages/experimental/client-ui-forge/src/client/menu-search.js';
  import OverviewAvatar from './OverviewAvatar.svelte';
  import { SEARCH_DELAY_MS } from './overview.svelte.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  import overview from '../../ported/packages/experimental/client-ui-forge/src/client/ChangeRequestOverview.module.css';
  let { url, list, choose, coarsePointer, t } = $props();
  let query = $state('');
  let attempt = $state(0);
  let listing = $state.raw(null);
  const search = { current: null };
  $effect(() => {
    const at = url, text = query, read = list;
    void attempt;
    return untrack(() => {
      const controller = new AbortController();
      const timer = setTimeout(() => {
        read(at, text, controller.signal).then(
          (value) => { if (!controller.signal.aborted) listing = { query: text, ok: true, value }; },
          () => { if (!controller.signal.aborted) listing = { query: text, ok: false }; },
        );
      }, text === '' ? 0 : SEARCH_DELAY_MS);
      return () => {
        clearTimeout(timer);
        controller.abort();
      };
    });
  });
  // Decided once, with the pointer accuracy of the render that opened the list.
  onMount(() => {
    if (coarsePointer) return;
    const frame = requestAnimationFrame(() => { search.current?.focus(); });
    return () => { cancelAnimationFrame(frame); };
  });
  // A listing of an earlier query is never shown or chosen from.
  const current = $derived(listing !== null && listing.query === query ? listing : null);
  const candidates = $derived(current !== null && current.ok ? current.value : []);
  const first = $derived(candidates[0]);
</script>
{#snippet searchIcon()}<IconSearchOutlineRegular size={14} />{/snippet}
{#snippet avatar(candidate)}<OverviewAvatar url={candidate.avatarUrl} login={candidate.login} size={16} />{/snippet}
<div class={overview.menuSearch}><Input ref={search} icon={searchIcon} value={query} aria-label={t('reviewers.search')} placeholder={t('reviewers.search')} onChange={(event) => { query = event.target.value; }} onKeyDown={(event) => { searchFieldKeyDown({ key: event.key, nativeEvent: event, stopPropagation: () => event.stopPropagation(), preventDefault: () => event.preventDefault() }, first === undefined ? undefined : () => { choose(first.login); }); }} /></div><div class={overview.menuRows}>{#if current === null}<div class={overview.menuStatus} role="status"><StateDot state="ongoing" />{t('reviewers.loading')}</div>{:else if !current.ok}<div class={overview.menuStatus} role="status"><span>{t('reviewers.loadFailed')}</span><Button size="sm" variant="outline" onClick={() => { attempt += 1; }}>{t('retry')}</Button></div>{:else if candidates.length === 0}<div class={overview.menuStatus}>{t('reviewers.empty')}</div>{:else}{#each candidates as candidate (candidate.login)}<MenuItemButton icon={(anchor) => avatar(anchor, () => candidate)} onSelect={() => { choose(candidate.login); }}>{#snippet children()}<span class={overview.candidate}><span class={css.ellipsis}>{candidate.login}</span>{#if candidate.name !== null && candidate.name !== candidate.login}<span class={overview.kind}>{candidate.name}</span>{/if}{#if candidate.suggested}<span class={overview.badge}>{t('reviewers.suggested')}</span>{/if}</span>{/snippet}</MenuItemButton>{/each}{/if}</div>
