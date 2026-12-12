<!-- Port of packages/client/ui-input-trigger/src/client/MenuView.tsx.
     Trigger candidate menu: renders the InputTriggerService menu store into the
     conversation.input.overlay anchor. Closed state renders nothing (the overlay
     slot stays mounted); groups render in roster order under localized title
     rows. A pending group keeps showing the items it already had (the reducer
     retains them across a query refinement) and falls back to two skeleton
     rows only while it has none; pointer picks route back through
     the service (combobox pattern — focus never leaves the textarea, so rows
     are mousedown-handled and the highlight is exposed via
     aria-activedescendant on the listbox). A row reads title, then the
     command-name alias when the title is not the name in another letter case
     (a localized title), then the description right-aligned. A source publishing crumbs gets a breadcrumb
     header pinned above the scrolling list.
     React → Svelte: useSyncExternalStore → snapshot(); useLayoutEffect/useEffect → $effect; refs → bind:element /
     bind:this; React's suppression of mouse handlers on a disabled <button> is kept by checking `disabled` in the
     crumb handler. A candidate `icon` that is not a string is either a Svelte glyph tagged as such (the product icon set,
     or `svelteGlyph()`), or a glyph in the original's form (a React icon component, from a source or command
     contribution), which glyph.js renders into the seat. -->
<script>
  import clsx from 'clsx';
  import MenuSurface from '../primitives/MenuSurface.svelte';
  import {useAnchoredMaxHeight} from '../primitives/hooks.svelte.js';
  import IconChevronRightOutlineRegular from '../ported/packages/client/ui-primitives/src/client/icons/components/IconChevronRightOutlineRegular.svelte';
  import {ReferenceIconRegular} from '../projected-ui/packages/client/ui-primitives/src/client/ReferenceIcon/index.js';
  import {snapshot} from '../sidebar-snapshot.js';
  import {elementGlyph, glyphRenderer} from './glyph.js';
  import css from '../ported/packages/client/ui-input-trigger/src/client/MenuView.module.css';

  /** @type {{menu: any, headers: any, onPick: (source: string, index: number, action?: string) => void, onCrumb: (source: string, index: number) => void, onHover: (source: string, index: number) => void, onDismiss: () => void, t: (key: string) => string}} */
  let {menu, headers, onPick, onCrumb, onHover, onDismiss, t} = $props();

  /** Height cap that fits the two headings and eight built-in command rows. */
  const MAX_HEIGHT = 400;
  /**
   * Viewport top margin: the conversation header's 76px block (title row plus
   * view tabs, ui-conversation) plus 8px of air, so a tall list stops below the
   * header instead of sliding under it.
   */
  const TOP_MARGIN = 84;

  /** DOM id of one option row (the aria-activedescendant target). */
  function optionId(source, index) {
    return `dsh-slash-option-${source}-${index}`;
  }

  const state = $derived(snapshot(menu));
  // The dismiss effect depends on `state.open` alone, as in the original's dependency list.
  const open = $derived(state.open);
  const crumbs = $derived(snapshot(headers));
  let list = $state(null);
  let viewport = $state(null);
  let hasOverflowBelow = $state(false);
  const listRef = {get current() { return list; }};
  // The list is bottom-anchored above the composer; clamp the design cap to
  // the space above it, re-measured on every store update (the anchor moves
  // when the composer grows).
  const maxHeight = useAnchoredMaxHeight(listRef, MAX_HEIGHT, () => state, TOP_MARGIN);
  function updateOverflowHint() {
    hasOverflowBelow = viewport !== null
      && viewport.scrollTop + viewport.clientHeight < viewport.scrollHeight - 1;
  }
  $effect(() => {
    void state; void maxHeight.current;
    updateOverflowHint();
  });
  const highlight = $derived(state.open ? state.highlight : null);
  // Focus stays in the textarea (combobox pattern), so the browser never
  // scrolls the active option into view on keyboard moves — do it here.
  $effect(() => {
    if (highlight === null) return;
    document.getElementById(optionId(highlight.source, highlight.index))
      ?.scrollIntoView({block:'nearest'});
  });
  // Dismiss on pointer outside the menu AND outside the composer card
  // (clicking the textarea or bottom bar must not close the menu).
  $effect(() => {
    if (!open) return;
    const dismiss = onDismiss;
    const onPointerDown = (ev) => {
      const target = ev.target;
      if (list?.contains(target)) return;
      const composerCard = list?.closest('[data-composer-card]');
      if (composerCard?.contains(target)) return;
      dismiss();
    };
    document.addEventListener('pointerdown', onPointerDown, true);
    return () => { document.removeEventListener('pointerdown', onPointerDown, true); };
  });
</script>

{#if state.open}
  <!-- The listbox role sits on the scrolling viewport, not this shell: a breadcrumb header is not an option, and a
       listbox may not carry one. Markup is written without whitespace between elements (React renders none);
       the comments below carry the original's inline notes.
       The empty text after MenuSurface is a guard, not content: MenuSurface (app/src/primitives) moves its last
       fragment node (the backing) to <body>, so a block ending on it removes every following sibling on teardown,
       the block's own anchor included, and the menu could never open again. -->
  <MenuSurface bind:element={list} className={css.menu} style={{maxHeight:maxHeight.current}} data-trigger-menu=""
    data-overflow-below={hasOverflowBelow || undefined}
  >{#each state.groups as group (group.source)}{@const trail = crumbs.get(group.source)}{#if trail !== undefined}<nav
    class={css.crumbs} aria-label={t('crumbs.aria')}
  >{#each trail as crumb, index (`${String(index)}-${crumb.value}`)}{#if index > 0}<span class={css.crumbSeparator}
    aria-hidden="true"><IconChevronRightOutlineRegular /></span>{/if}<button
      type="button"
      class={clsx(css.crumb, crumb.current === true && css.crumbCurrent)}
      aria-current={crumb.current === true ? 'location' : undefined}
      disabled={crumb.current === true}
      onmousedown={(ev) => {
        // mousedown, not click: the composer keeps focus, same as a row.
        if (ev.currentTarget.disabled) return;
        ev.preventDefault();
        onCrumb(group.source, index);
      }}
    >{crumb.label}</button>{/each}</nav>{/if}{/each}<!-- svelte-ignore a11y_aria_activedescendant_has_tabindex (the original listbox carries no tabindex) --><div
      bind:this={viewport}
      class={css.viewport}
      role="listbox"
      aria-label={t('suggestions.aria')}
      aria-activedescendant={highlight !== null ? optionId(highlight.source, highlight.index) : undefined}
      onscroll={updateOverflowHint}
    >{#each state.groups as group (group.source)}{#if !(group.status === 'ready' && group.items.length === 0)}<!--
      Source names key the dictionary open-endedly: the lookup chain returns an unknown key verbatim, so an
      unregistered source shows its raw name.
      -->{#if !(group.showGroupTitle === false || group.items.some(item => item.section !== undefined))}<div
        class={css.groupTitle} role="presentation" data-source={group.source}>{t(group.source)}</div>{/if}{#if group.status === 'pending' && group.items.length === 0}<div
        role="status" aria-label={t('loading')} data-source={group.source}
      ><div class={css.skeletonRow}><span class={css.skeletonBar} style="width: 32%;"></span></div><div
        class={css.skeletonRow}><span class={css.skeletonBar} style="width: 48%;"></span></div></div>{:else}{#each group.items as item, index (optionId(group.source, index))}{@const active = highlight !== null && highlight.source === group.source && highlight.index === index}{#if item.section !== undefined && item.section !== group.items[index - 1]?.section}<div
        class={css.sectionTitle} role="presentation">{item.section}</div>{/if}<button
        id={optionId(group.source, index)}
        type="button"
        role="option"
        aria-selected={active}
        class={clsx(css.item, active && css.active)}
        onmousedown={(ev) => {
          // mousedown, not click: the textarea keeps focus (combobox pattern) — preventing default stops the focus
          // steal, and the pick runs before any blur-driven teardown.
          ev.preventDefault();
          onPick(group.source, index);
        }}
        onmousemove={active ? undefined : () => {
          // mousemove, not mouseenter: real pointer motion moves the shared highlight; keyboard scrolling rows under
          // a resting pointer must not steal it back.
          onHover(group.source, index);
        }}
      >{#if item.icon !== undefined}<span class={css.itemIcon} aria-hidden="true" {@attach elementGlyph(item.icon, {size: 14})}
        >{#if glyphRenderer(item.icon) === 'token'}<ReferenceIconRegular kind={item.icon} size={14} />{:else if glyphRenderer(item.icon) === 'svelte'}<item.icon
          size={14} />{/if}</span
      >{/if}<span class={css.itemName}>{item.label ?? item.name}</span>{#if item.label !== undefined && item.label.toLowerCase() !== item.name.toLowerCase()}<span
        class={css.itemAlias}>{item.name}</span>{/if}{#if item.description !== undefined}<span
        class={css.itemDescription}>{item.description}</span>{/if}{#if item.drill === true}<span
        class={css.trailing}
      ><!-- Visual hint only: Tab drills the highlighted row (the keyboard twin of the chevron, which owns the aria
        label). --><span class={css.drillHintText} aria-hidden="true">{t('drill.hint')}</span><kbd
        class={css.drillHint} aria-hidden="true">{t('drill.key')}</kbd><!-- svelte-ignore a11y_interactive_supports_focus (the original chevron carries no tabindex) --><span
          role="button"
          aria-label={t('drill.aria')}
          class={css.drill}
          onmousedown={(ev) => {
            // mousedown so the composer keeps focus, same as the row; stopPropagation keeps the row's settling pick
            // out of it.
            ev.preventDefault();
            ev.stopPropagation();
            onPick(group.source, index, 'drill');
          }}
        ><IconChevronRightOutlineRegular size={12} /></span></span>{/if}</button>{/each}{/if}{/if}{/each}</div></MenuSurface>{''}
{/if}
