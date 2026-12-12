<!-- Port of ConversationSessionHeader (packages/client/ui-conversation/src/client/skeleton/ConversationSession.tsx:
     109-262): the Session's breadcrumbs (with the `lineage` seat), header actions, utilities and the Session context
     menu button, the corner seat, and the View tab row of the registered `conversation.view` entries. While
     `conversation.session.header.views.actions` has an entry, the row folds the preferred Views past its width budget
     (one tab per 120px after 48px, :121-151) and the More launcher (ViewsMoreMenu, :27-44) opens that slot with every
     View past the row, pinned state and the open/pin callbacks. Difference: View tab labels have no overflow tooltip. -->
<script>
  import ForwardSlot from '../ForwardSlot.svelte';
  import FactoryOutlet from '../FactoryOutlet.svelte';
  import {resolveActiveView} from '../client-modules/packages/client/ui-conversation/src/client/view-selection.js';
  import Menu from '../primitives/Menu.svelte';
  import Button from '../primitives/Button.svelte';
  import Tooltip from '../primitives/Tooltip.svelte';
  import {IconEllipsisOutlineRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-conversation/src/client/skeleton/ConversationRoot.module.css';
  let {sessionId, hideChrome = false, useSessions, useConversationViews, useViewSelection, useEntryPins, useEntryActions,
    renderSlot, renderFactorySlot, open, selectView, setPinned, t} = $props();
  const FIXED_VIEW_ID = 'chat';
  const absent = select => select(undefined);
  const tabs = $derived(useConversationViews(value => value) ?? []);
  const selectedId = $derived(useViewSelection(value => value?.view ?? null));
  const active = $derived(resolveActiveView(tabs, selectedId));
  const unpinned = $derived((useEntryPins ?? absent)(ids => ids) ?? []);
  // ConversationSession.tsx:74-92 deriveAncestry: subagent and side Sessions lead back to a listed ancestor.
  const ancestry = $derived((useSessions ?? absent)(list => {
    const chain = [], seen = new Set();
    let cursor = sessionId;
    while (cursor !== undefined && list !== undefined && !seen.has(cursor)) {
      seen.add(cursor);
      const summary = list.byId[cursor];
      if (summary === undefined) break;
      chain.unshift({id:summary.id, displayTitle:summary.displayTitle, subagent:summary.origin === 'subagent'});
      if (summary.origin !== 'subagent' && summary.origin !== 'side') break;
      cursor = summary.parentId;
    }
    return chain;
  }) ?? []);
  const hasEntryActions = $derived(Boolean((useEntryActions ?? absent)(registered => registered)));
  const showTabs = $derived(!hideChrome && tabs.length > 1);
  let visibleViewLimit = $state(Number.POSITIVE_INFINITY);
  // Observe only the row's width while the More menu exists (ConversationSession.tsx:127-142).
  function measureRow(row) {
    if (typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(entries => {
      for (const entry of entries) {
        for (const size of entry.borderBoxSize ?? []) visibleViewLimit = Math.max(1, Math.floor((Math.round(size.inlineSize) - 48) / 120));
      }
    });
    observer.observe(row, {box:'border-box'});
    return {destroy() { observer.disconnect(); }};
  }
  const folded = $derived.by(() => {
    const preferred = [...tabs.filter(tab => tab.id === FIXED_VIEW_ID),
      ...tabs.filter(tab => tab.id !== FIXED_VIEW_ID && !unpinned.includes(tab.id))];
    const visibleTabs = hasEntryActions ? preferred.slice(0, visibleViewLimit) : preferred;
    const visibleIds = new Set(visibleTabs.map(tab => tab.id));
    return {visibleTabs, moreTabs:tabs.filter(tab => !visibleIds.has(tab.id))};
  });
  const visibleTabs = $derived(folded.visibleTabs);
  const currentInMore = $derived(folded.moreTabs.some(tab => tab.id === active?.id));
  let moreOpen = $state(false);
  const dismissMore = () => { moreOpen = false; };
  const moreOwner = $derived({entries:folded.moreTabs.map(viewTab => ({id:viewTab.id, label:viewTab.label,
    pinned:!unpinned.includes(viewTab.id), active:viewTab.id === active?.id})), onOpen:id => selectView(id),
    onPinnedChange:(id, pinned) => setPinned?.(id, pinned), onDismiss:dismissMore});
</script>
{#snippet moreAnchor()}<Tooltip label={t('session.moreViews')} portal><Button size="sm" className={[css.viewsMore, currentInMore && css.viewsMoreActive].filter(Boolean).join(' ')}
  aria-label={t('session.moreViews')} aria-haspopup="menu" aria-expanded={moreOpen} data-views-more=""
  onClick={() => { moreOpen = !moreOpen; }}><IconEllipsisOutlineRegular size={13} /></Button></Tooltip>{/snippet}
{#snippet crumbTitle(summary, last)}{#if last}<span class={[css.crumb, css.crumbCurrent]}>{summary.displayTitle}</span>{:else}<button
  type="button" class={css.crumb} onclick={() => open(summary.id)}>{summary.displayTitle}</button>{/if}{/snippet}
<div class={css.titleRow}>{#if !hideChrome}<div class={css.titleCluster}><nav class={css.crumbs} aria-label={t('session.hierarchy')}>{#each
  ancestry as summary, index (summary.id)}{@const last = index === ancestry.length - 1}{@const lineageOwner = {lineageSessionId:summary.id,
  displayTitle:summary.displayTitle, ...(last ? {} : {openTitle:() => open(summary.id)})}}<span class={css.crumbSeg}>{#if index > 0}<span
  class={css.crumbSep}>/</span>{/if}{#if last || summary.subagent}{#if summary.subagent}{#snippet fallback()}{@render crumbTitle(summary, last)}{/snippet}<ForwardSlot
  request={renderSlot('conversation.session.header.lineage', lineageOwner)} {fallback} />{:else}{@render crumbTitle(summary, last)}<ForwardSlot
  request={renderSlot('conversation.session.header.lineage', lineageOwner)} />{/if}{:else}{@render crumbTitle(summary, last)}{/if}</span>{/each}{#if
  ancestry.length === 0}<span class={css.crumbCurrent}>{sessionId}</span>{/if}</nav><div class={css.headerActions}><ForwardSlot
  request={renderSlot('conversation.session.header.actions', {})} /></div></div><div class={css.headerUtilities}><ForwardSlot
  request={renderSlot('conversation.session.header.utilities', {})} /><FactoryOutlet request={renderFactorySlot('contextMenu.button', {
  target:{kind:'sessionHeader', value:{sessionId}}, label:t('header.more'), size:'sm'})} /></div>{/if}<div class={css.headerCorner}
  data-conversation-header-corner=""><ForwardSlot request={renderSlot('conversation.session.header.corner', {})} /></div></div>{#if
  showTabs}<div class={css.tabs} use:measureRow><div class={css.viewTabs} role="tablist" data-conversation-tabs="">{#each visibleTabs as viewTab (viewTab.id)}<button
  type="button" role="tab" aria-selected={viewTab.id === active?.id} class={[css.tab, viewTab.id === active?.id && css.tabActive]}
  onclick={() => selectView(viewTab.id)}><span class={css.tabLabel}>{viewTab.label}</span></button>{/each}</div>{#if hasEntryActions}<Menu
  open={moreOpen} onClose={dismissMore} portal autoFocus className={css.viewsMoreAnchor} listClassName={css.viewsMoreMenu} anchor={moreAnchor}><ForwardSlot
  request={renderSlot('conversation.session.header.views.actions', moreOwner)} /></Menu>{/if}</div>{/if}
