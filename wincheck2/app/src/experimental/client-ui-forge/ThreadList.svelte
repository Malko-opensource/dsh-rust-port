<!-- Port of client-ui-forge/src/client/ThreadList.tsx: a change request's threads grouped by file, narrowed by resolution. -->
<script module>
  function meta(thread, place, t) {
    const replies = thread.comments.length - 1;
    const parts = [];
    if (thread.subject === 'file') parts.push(t('thread.fileLevel'));
    else if (place.kind === 'line') parts.push(anchorRange(place.side, place));
    else if (thread.original !== null) {
      parts.push(t('thread.originally', { range: anchorRange(thread.side, thread.original) }), t('thread.onCommit', { commit: thread.original.commit.slice(0, 7) }));
    }
    if (replies > 0) parts.push(t('thread.replies', { count: replies }));
    return parts.join(' · ');
  }
  /** Whether the list floats over the files or takes their width, which its narrow-view styles decide. */
  function covers(pane) {
    return pane != null && getComputedStyle(pane).position === 'absolute';
  }
  /** The first comment as one line of plain text, without raw HTML and Markdown marks. */
  function plainExcerpt(body) {
    return body.replace(/<[^>]*>/g, ' ').replace(/!?\[([^\]]*)\]\([^)]*\)/g, '$1').replace(/^\s*(?:#{1,6}|>)\s*/gm, '')
      .replace(/\*\*|__|~~|`/g, '').replace(/\s+/g, ' ').trim();
  }
</script>
<script>
  import { untrack } from 'svelte';
  import Tag from '../../primitives/Tag.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { IconChevronLeftOutlineRegular, IconCloseOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { anchorRange, inFileOrder, passesFilter, THREAD_FILTERS } from '../../client-modules/packages/experimental/client-ui-forge/src/client/review-threads.js';
  import Avatar from './Avatar.svelte';
  import FileLabel from './FileLabel.svelte';
  import ForgeGlyph from './ForgeGlyph.svelte';
  import SegmentedChoice from './SegmentedChoice.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ThreadList.module.css';
  let props = $props();
  const t = $derived(props.t);
  const threads = $derived(props.entries.map(entry => entry.thread));
  const counts = $derived(Object.fromEntries(THREAD_FILTERS.map(item => [item, threads.filter(thread => passesFilter(thread, item)).length])));
  const groups = $derived.by(() => {
    const { entries, files, filter } = props;
    const known = new Map(files.map((file, index) => [file.path, { file, index }]));
    const byPath = new Map();
    for (const entry of entries) {
      if (!passesFilter(entry.thread, filter)) continue;
      const list = byPath.get(entry.thread.path);
      if (list === undefined) byPath.set(entry.thread.path, [entry]);
      else list.push(entry);
    }
    const position = (path) => known.get(path)?.index ?? files.length;
    return [...byPath].sort(([a], [b]) => position(a) - position(b) || a.localeCompare(b))
      .map(([path, list]) => [path, inFileOrder(list, known.get(path)?.file)]);
  });
  let pane;
  // Runs when the reader opens the list (claim), before the browser paints the pane.
  $effect(() => {
    if (!props.claim) return;
    untrack(() => {
      props.claimed();
      if (covers(pane)) pane.focus({ preventScroll: true });
    });
  });
  const escape = (event) => {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    event.stopPropagation();
    props.close();
  };
  const open = (entry) => { props.open(entry, covers(pane)); };
</script>
{#snippet item(entry)}{@const thread = entry.thread}{@const place = entry.place}{@const first = thread.comments[0]}<button type="button" class={css.item} data-forge-thread-item={thread.id} onclick={() => { open(entry); }}><Avatar author={first?.author ?? null} size={22} /><span class={css.itemMain}><span class={css.meta}>{meta(thread, place, t)}</span><span class={css.excerpt}>{plainExcerpt(first?.body ?? '')}</span><span class={css.tags}>{#if place.kind === 'outdated'}<Tag tone="warning">{t('thread.outdatedTag')}</Tag>{/if}{#if place.kind === 'elsewhere'}<Tag tone="neutral">{t('thread.elsewhereTag')}</Tag>{/if}{#if thread.resolved}<Tag tone="success">{t('thread.filter.resolved')}</Tag>{/if}{#if first?.author?.bot === true}<Tag tone="outline">{t('thread.bot')}</Tag>{/if}</span></span></button>{/snippet}
<div class={css.scrim} aria-hidden="true" onclick={props.close}></div><!-- svelte-ignore a11y_no_noninteractive_element_interactions --><aside bind:this={pane} class={css.pane} tabindex="-1" aria-label={t('thread.listAria', { count: threads.length })} data-forge-thread-list="" onkeydown={escape}><div class={css.header}><button type="button" class={css.back} onclick={props.close}><IconChevronLeftOutlineRegular size={14} />{t('thread.back')}</button><span class={css.title}>{t('thread.list')}</span><span class={css.total}>{threads.length}</span><span class={css.spacer}></span><Tooltip label={t('thread.close')} side="bottom" delayMs={500}>{#snippet children(attach, events)}<button type="button" class={css.close} aria-label={t('thread.close')} use:attach {...events({ onclick: props.close })}><IconCloseOutlineRegular size={14} /></button>{/snippet}</Tooltip></div><div class={css.filters}><SegmentedChoice label={t('thread.filterAria')} value={props.filter} choose={props.choose} segments={THREAD_FILTERS.map(item => ({ value: item, label: t(`thread.filter.${item}`), count: counts[item], disabledTip: null }))} /></div><div class={css.rows}>{#if threads.length === 0}<div class={css.note}>{t('thread.empty')}</div>{:else if groups.length === 0}<div class={css.note}>{t('thread.none')}</div>{:else}{#each groups as [path, list] (path)}<section class={css.group} data-forge-thread-group={path}><h3 class={css.path}><FileLabel {path} /></h3>{#each list as entry (entry.thread.id)}{@render item(entry)}{/each}</section>{/each}{/if}</div><div class={css.footer}>{#if props.truncated}{t('thread.truncated', { count: threads.length })}{' · '}{/if}<button type="button" class={css.link} onclick={() => { props.openLink(props.url); }}><ForgeGlyph forge={props.forge} />{t('thread.openAll')}</button></div></aside>
